//! Films made up for tests, by the format's rules: nothing of a game's is in them.

#[derive(Default)]
struct Bits(Vec<bool>);

impl Bits {
    fn put(&mut self, value: u32, count: usize) -> &mut Self {
        self.0.extend((0..count).map(|n| value >> n & 1 == 1));
        self
    }
    fn align(&mut self) {
        self.0.resize(self.0.len().next_multiple_of(32), false);
    }
    fn bytes(&self) -> Vec<u8> {
        self.0.chunks(8).map(|bits| bits.iter().rev().fold(0, |byte, &bit| byte << 1 | bit as u8)).collect()
    }
}

/// A plane `side` wide and high whose blocks are all of one kind and, if that takes them, colour.
fn plane(bits: &mut Bits, side: usize, kind: u32, colour: u8) {
    // All 23 trees are plain numbers.
    bits.put(0, 32).put(0, 32).put(0, 28);
    let blocks = (side / 8 * side / 8) as u32;
    bits.put(blocks, 10).put(1, 1).put(kind, 4);
    bits.put(0, if side == 8 { 9 } else { 10 });
    match kind {
        6 => bits.put(blocks, 10).put(1, 1).put(colour as u32 >> 4, 4).put(colour as u32 & 15, 4),
        _ => bits.put(0, 10),
    };
    // Patterns, ways across and down, first numbers of both kinds, and runs.
    bits.put(0, 10);
    for _ in 0..2 {
        match kind {
            2 => bits.put(blocks, 10).put(1, 1).put(0, 4),
            _ => bits.put(0, 10),
        };
    }
    bits.put(0, 30);
    bits.align();
}

fn picture(kind: u32, colours: [u8; 3]) -> Vec<u8> {
    let (mut bright, mut colour) = (Bits::default(), Bits::default());
    plane(&mut bright, 16, kind, colours[0]);
    plane(&mut colour, 8, kind, colours[1]);
    plane(&mut colour, 8, kind, colours[2]);
    let bright = bright.bytes();
    [(4 + bright.len() as u32).to_le_bytes().to_vec(), bright, colour.bytes()].concat()
}

/// Two blocks of sound, nothing but their constant wave.
fn sound() -> Vec<u8> {
    let mut bits = Bits::default();
    for _ in 0..2 {
        // Half of 2 to the 12th, and nothing of the fastest wave; 25 scales; no other waves.
        bits.put(12, 5).put(1 << 22, 23).put(0, 1).put(0, 29);
        for _ in 0..25 {
            bits.put(0, 8);
        }
        for _ in 0..8 {
            bits.put(1, 1).put(15, 4).put(0, 4);
        }
        bits.align();
    }
    let packet = [15360_u32.to_le_bytes().to_vec(), bits.bytes()].concat();
    [(packet.len() as u32).to_le_bytes().to_vec(), packet].concat()
}

/// Sixteen by sixteen at fifteen pictures a second, with sound: a white picture, one that keeps it,
/// one moved by nothing, and so on.
pub fn film(frames: u32) -> Vec<u8> {
    let table = 44 + 12 + 4 * (frames + 1);
    let (mut places, mut pictures) = (Vec::new(), Vec::new());
    for n in 0..frames {
        places.push(table + pictures.len() as u32);
        pictures.extend(sound());
        pictures.extend(match n % 3 {
            0 => picture(6, [235, 128, 128]),
            1 => picture(0, [0; 3]),
            _ => picture(2, [0; 3]),
        });
    }
    places.push(table + pictures.len() as u32);
    let mut film = b"BIKi".to_vec();
    let words = [table + pictures.len() as u32 - 8, frames, 0, frames, 16, 16, 15, 1, 0, 1, 0, 44100 | 0xe000 << 16, 0];
    film.extend(words.iter().chain(&places).flat_map(|word| word.to_le_bytes()));
    film.extend(pictures);
    film
}
