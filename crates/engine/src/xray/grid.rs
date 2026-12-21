use crate::geom::shape_poly_set::ShapePolySet;

const SAMPLES: usize = 4;

/// A square grid over the board, in board units.
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    pub left: f64,
    pub top: f64,
    pub cell: f64,
    pub columns: usize,
    pub rows: usize,
}

impl Grid {
    pub fn cells(&self) -> usize {
        self.columns * self.rows
    }

    pub fn cell_at(&self, x: f64, y: f64) -> usize {
        let pick = |value: f64, count: usize| ((value / self.cell).floor().max(0.0) as usize).min(count - 1);
        pick(y - self.top, self.rows) * self.columns + pick(x - self.left, self.columns)
    }

    pub fn centre(&self, index: usize) -> (f64, f64) {
        let (column, row) = (index % self.columns, index / self.columns);
        (self.left + (column as f64 + 0.5) * self.cell, self.top + (row as f64 + 0.5) * self.cell)
    }

    /// The share of each cell that lies inside the polygons (even-odd, sampled).
    pub fn coverage(&self, polygons: &ShapePolySet) -> Vec<f64> {
        let step = self.cell / SAMPLES as f64;
        let lines = self.rows * SAMPLES;
        let mut crossings: Vec<Vec<f64>> = vec![Vec::new(); lines];
        for outline in 0..polygons.outline_count() {
            let holes = (0..polygons.hole_count(outline)).map(|hole| polygons.chole(outline, hole));
            for chain in std::iter::once(polygons.coutline(outline)).chain(holes) {
                let points = chain.cpoints();
                for (index, &from) in points.iter().enumerate() {
                    let to = points[(index + 1) % points.len()];
                    let (x0, y0, x1, y1) = (f64::from(from.x), f64::from(from.y), f64::from(to.x), f64::from(to.y));
                    if y0 == y1 {
                        continue;
                    }
                    let line = |y: f64| ((y - self.top) / step - 0.5).ceil().max(0.0) as usize;
                    for at in line(y0.min(y1))..line(y0.max(y1)).min(lines) {
                        let y = self.top + (at as f64 + 0.5) * step;
                        crossings[at].push(x0 + (x1 - x0) * (y - y0) / (y1 - y0));
                    }
                }
            }
        }
        let mut covered = vec![0u32; self.cells()];
        let across = self.columns * SAMPLES;
        for (line, found) in crossings.iter_mut().enumerate() {
            found.sort_by(f64::total_cmp);
            let sample = |x: f64| (((x - self.left) / step - 0.5).ceil().max(0.0) as usize).min(across);
            for span in found.chunks_exact(2) {
                for at in sample(span[0])..sample(span[1]) {
                    covered[(line / SAMPLES) * self.columns + at / SAMPLES] += 1;
                }
            }
        }
        covered.into_iter().map(|count| f64::from(count) / (SAMPLES * SAMPLES) as f64).collect()
    }
}
