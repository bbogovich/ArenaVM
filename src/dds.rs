//! DirectDraw Surface textures: compressed DXT1, DXT3 and DXT5, top mip level only.
//! Bounded and read-only, like the other format readers.
use crate::texture::RgbaImage;
use anyhow::{bail, ensure, Result};

fn rgb565(v: u16) -> [u8; 3] {
    let r = (v >> 11) & 31;
    let g = (v >> 5) & 63;
    let b = v & 31;
    [(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8]
}

fn mix(a: u8, b: u8, ta: u32, tb: u32, total: u32) -> u8 {
    ((a as u32 * ta + b as u32 * tb) / total) as u8
}

/// The four colours of a block; `three` selects DXT1's punch-through mode when `c0 <= c1`.
fn palette(block: &[u8], opaque_only: bool) -> [[u8; 4]; 4] {
    let c0 = u16::from_le_bytes([block[0], block[1]]);
    let c1 = u16::from_le_bytes([block[2], block[3]]);
    let (a, b) = (rgb565(c0), rgb565(c1));
    let blend = |ta, tb, total| {
        [mix(a[0], b[0], ta, tb, total), mix(a[1], b[1], ta, tb, total), mix(a[2], b[2], ta, tb, total), 255]
    };
    let first = [a[0], a[1], a[2], 255];
    let second = [b[0], b[1], b[2], 255];
    if opaque_only || c0 > c1 {
        [first, second, blend(2, 1, 3), blend(1, 2, 3)]
    } else {
        [first, second, blend(1, 1, 2), [0, 0, 0, 0]]
    }
}

pub fn decode(b: &[u8]) -> Result<RgbaImage> {
    ensure!(b.len() >= 128 && &b[..4] == b"DDS ", "Expected a DDS file");
    let int = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let (height, width) = (int(12) as usize, int(16) as usize);
    ensure!(width > 0 && height > 0 && width <= 8192 && height <= 8192, "Invalid DDS size");
    ensure!(int(80) & 4 != 0, "Only compressed DDS files are supported");
    let block_size = match &b[84..88] {
        b"DXT1" => 8,
        b"DXT3" | b"DXT5" => 16,
        other => bail!("Unsupported DDS format {}", String::from_utf8_lossy(other)),
    };
    let kind = b[87];
    let (across, down) = (width.div_ceil(4), height.div_ceil(4));
    let data = b
        .get(128..128 + across * down * block_size)
        .ok_or_else(|| anyhow::anyhow!("Truncated DDS data"))?;
    let mut pixels = vec![0u8; width * height * 4];
    for (i, block) in data.chunks_exact(block_size).enumerate() {
        let (bx, by) = (i % across, i / across);
        let (alpha, colour) = block.split_at(block_size - 8);
        let colours = palette(colour, block_size == 16);
        let indices = u32::from_le_bytes([colour[4], colour[5], colour[6], colour[7]]);
        let smooth = if kind == b'5' {
            let (a0, a1) = (alpha[0] as u32, alpha[1] as u32);
            let mut table = [a0, a1, 0, 0, 0, 0, 0, 0];
            for k in 2..8u32 {
                table[k as usize] = if a0 > a1 {
                    (a0 * (8 - k) + a1 * (k - 1)) / 7
                } else if k < 6 {
                    (a0 * (6 - k) + a1 * (k - 1)) / 5
                } else if k == 6 {
                    0
                } else {
                    255
                };
            }
            let bits = alpha[2..8].iter().rev().fold(0u64, |acc, &v| (acc << 8) | v as u64);
            Some((table, bits))
        } else {
            None
        };
        for y in 0..4 {
            for x in 0..4 {
                let (px, py) = (bx * 4 + x, by * 4 + y);
                if px >= width || py >= height {
                    continue;
                }
                let at = y * 4 + x;
                let mut colour = colours[(indices >> (at * 2)) as usize & 3];
                if let Some((table, bits)) = smooth {
                    colour[3] = table[(bits >> (at * 3)) as usize & 7] as u8;
                } else if block_size == 16 {
                    let nibble = (alpha[at / 2] >> ((at % 2) * 4)) & 15;
                    colour[3] = nibble * 17;
                }
                let out = (py * width + px) * 4;
                pixels[out..out + 4].copy_from_slice(&colour);
            }
        }
    }
    Ok(RgbaImage { width: width as u16, height: height as u16, pixels })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn file(tag: &[u8; 4], w: u32, h: u32, data: &[u8]) -> Vec<u8> {
        let mut b = vec![0u8; 128];
        b[..4].copy_from_slice(b"DDS ");
        b[12..16].copy_from_slice(&h.to_le_bytes());
        b[16..20].copy_from_slice(&w.to_le_bytes());
        b[80..84].copy_from_slice(&4u32.to_le_bytes());
        b[84..88].copy_from_slice(tag);
        b.extend_from_slice(data);
        b
    }
    #[test]
    fn dxt3_keeps_explicit_alpha_and_colour() {
        // Alpha nibbles: first pixel 0xF, the rest 0. Colour 0 is pure red, index 0 everywhere.
        let mut block = vec![0x0F, 0, 0, 0, 0, 0, 0, 0];
        block.extend_from_slice(&[0x00, 0xF8, 0x00, 0x00, 0, 0, 0, 0]);
        let image = decode(&file(b"DXT3", 4, 4, &block)).unwrap();
        assert_eq!(&image.pixels[..4], &[255, 0, 0, 255]);
        assert_eq!(&image.pixels[4..8], &[255, 0, 0, 0]);
    }
    #[test]
    fn dxt1_uses_punch_through_when_ordered_low() {
        // c0 <= c1 selects three colours plus transparent; index 3 everywhere.
        let block = [0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let image = decode(&file(b"DXT1", 4, 4, &block)).unwrap();
        assert_eq!(&image.pixels[..4], &[0, 0, 0, 0]);
    }
    #[test]
    fn rejects_truncated_and_foreign_files() {
        assert!(decode(&[0; 10]).is_err());
        assert!(decode(&file(b"DXT5", 4, 4, &[0; 4])).is_err());
        assert!(decode(&file(b"ATI2", 4, 4, &[0; 16])).is_err());
    }
}
