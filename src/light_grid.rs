//! The light a map keeps for things that aren't part of it: in every cell of a coarse grid, light
//! from all sides, light from one, and where that one is. Worked out from the maps' own lump, whose
//! size fits this cell size in all of a game's 104 maps, and published descriptions.
use crate::parts::md3::direction;
use macroquad::prelude::*;

const CELL: Vec3 = Vec3::new(64., 64., 128.);

#[derive(Debug)]
pub struct LightGrid {
    origin: Vec3,
    counts: [usize; 3],
    cells: Vec<[u8; 8]>,
}
/// The light at one place, 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub ambient: Vec3,
    pub directed: Vec3,
    /// Towards where the directed light comes from.
    pub toward: Vec3,
}
impl Light {
    pub const FULL: Self = Self { ambient: Vec3::splat(255.), directed: Vec3::ZERO, toward: Vec3::Z };
    /// What falls on a surface facing `normal`.
    pub fn shade(&self, normal: Vec3) -> [u8; 4] {
        let c = (self.ambient + self.directed * normal.dot(self.toward).max(0.)).min(Vec3::splat(255.));
        [c.x as u8, c.y as u8, c.z as u8, 255]
    }
}
impl LightGrid {
    /// None when the lump isn't the size the world's box asks for.
    pub fn parse(lump: &[u8], min: Vec3, max: Vec3) -> Option<Self> {
        let first = (min / CELL).ceil();
        let counts = ((max / CELL).floor() - first + 1.).max(Vec3::ZERO);
        let counts = [counts.x as usize, counts.y as usize, counts.z as usize];
        let cells = lump.chunks_exact(8).map(|c| std::array::from_fn(|i| c[i])).collect::<Vec<_>>();
        (!cells.is_empty() && lump.len() == counts.iter().product::<usize>() * 8).then_some(Self { origin: first * CELL, counts, cells })
    }
    /// The light at a point, mixed from the cells around it. Those inside walls are black and don't
    /// count; None when all of them are.
    pub fn at(&self, point: Vec3) -> Option<Light> {
        let last = vec3(self.counts[0] as f32, self.counts[1] as f32, self.counts[2] as f32) - 1.;
        let p = ((point - self.origin) / CELL).clamp(Vec3::ZERO, last);
        let (base, part) = (p.floor(), p.fract());
        let (mut ambient, mut directed, mut toward, mut total) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.);
        for corner in 0..8 {
            let mut weight = 1.;
            let mut index = 0;
            for axis in (0..3).rev() {
                let up = corner >> axis & 1;
                weight *= if up == 1 { part[axis] } else { 1. - part[axis] };
                index = index * self.counts[axis] + (base[axis] as usize + up).min(self.counts[axis] - 1);
            }
            let c = self.cells[index];
            if c[..3] == [0; 3] {
                continue;
            }
            let color = |i: usize| vec3(c[i] as f32, c[i + 1] as f32, c[i + 2] as f32);
            ambient += color(0) * weight;
            directed += color(3) * weight;
            toward += direction([c[6], c[7]]) * weight;
            total += weight;
        }
        (total > 0.001).then(|| Light { ambient: ambient / total, directed: directed / total, toward: toward.normalize_or(Vec3::Z) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two cells along x, the first dim with light from above, the second bright.
    fn grid(first: [u8; 8]) -> LightGrid {
        LightGrid::parse(&[first, [100, 100, 100, 0, 0, 0, 0, 0]].concat(), vec3(-10., -10., -10.), vec3(70., 10., 10.)).unwrap()
    }
    #[test]
    fn light_is_mixed_from_the_cells_around() {
        let g = grid([20, 20, 20, 80, 0, 0, 0, 0]);
        let light = g.at(vec3(32., 0., 0.)).unwrap();
        assert_eq!((light.ambient, light.directed), (Vec3::splat(60.), vec3(40., 0., 0.)));
        assert_eq!(light.shade(Vec3::Z), [100, 60, 60, 255]);
        assert_eq!(light.shade(-Vec3::Z), [60, 60, 60, 255], "facing away");
        assert_eq!(g.at(vec3(-500., 0., 900.)).unwrap().ambient, Vec3::splat(20.), "outside is the nearest");
    }
    #[test]
    fn a_cell_in_a_wall_does_not_darken() {
        let g = grid([0; 8]);
        assert_eq!(g.at(vec3(32., 0., 0.)).unwrap().ambient, Vec3::splat(100.));
        assert!(g.at(Vec3::ZERO).is_none());
    }
    #[test]
    fn a_lump_of_another_size_is_left_alone() {
        assert!(LightGrid::parse(&[1; 24], vec3(-10., -10., -10.), vec3(70., 10., 10.)).is_none());
    }
}
