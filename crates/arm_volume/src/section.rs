//! Horizontal sections of atlas surfaces, measured as R14f section 1.2 did
//! (its script `slice2.py`, brought here): each surface is cut by the plane
//! z = const, each section is filled on a raster, and the area of each
//! structure, their union, the area claimed twice, and the convex hull of all
//! section points are measured. The "void in hull" is the hull less the
//! union; the hull stands in for the space inside the deep fascia and is an
//! upper bound on it.

use crate::sources::Surface;

/// One level's measurements, areas in mm².
#[derive(Clone, Debug, Default)]
pub struct Section {
    pub z: f64,
    pub hull: f64,
    pub hull_perimeter: f64,
    /// Area of each structure, in the order given.
    pub areas: Vec<f64>,
    pub union: f64,
    pub overlap: f64,
}

impl Section {
    pub fn void(&self) -> f64 {
        self.hull - self.union
    }
}

/// The segments in which the plane z cuts a surface.
fn segments(surface: &Surface, z: f64) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    for t in &surface.triangles {
        let p = t.map(|i| surface.vertices[i as usize]);
        let lo = p.iter().map(|v| v[2]).fold(f64::INFINITY, f64::min);
        let hi = p.iter().map(|v| v[2]).fold(f64::NEG_INFINITY, f64::max);
        if lo > z || hi < z {
            continue;
        }
        let mut points = Vec::new();
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (da, db) = (p[a][2] - z, p[b][2] - z);
            if (da < 0.0) != (db < 0.0) {
                let u = da / (da - db);
                points.push([
                    p[a][0] + u * (p[b][0] - p[a][0]),
                    p[a][1] + u * (p[b][1] - p[a][1]),
                ]);
            }
        }
        if let [a, b] = points.as_slice() {
            out.push([*a, *b]);
        }
    }
    out
}

/// The convex hull's area and perimeter (Andrew's monotone chain).
fn hull(points: &[[f64; 2]]) -> (f64, f64) {
    let mut p: Vec<[f64; 2]> = points.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return (0.0, 0.0);
    }
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    let n = lower.len();
    let mut area = 0.0;
    let mut perimeter = 0.0;
    for k in 0..n {
        let (a, b) = (lower[k], lower[(k + 1) % n]);
        area += a[0] * b[1] - b[0] * a[1];
        perimeter += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    }
    (0.5 * area.abs(), perimeter)
}

/// The section of `surfaces` at height `z`, filled on a raster of `h` mm.
pub fn section(surfaces: &[&Surface], z: f64, h: f64) -> Section {
    let cut: Vec<Vec<[[f64; 2]; 2]>> = surfaces.iter().map(|s| segments(s, z)).collect();
    let all: Vec<[f64; 2]> = cut
        .iter()
        .flatten()
        .flat_map(|s| s.iter().copied())
        .collect();
    if all.is_empty() {
        return Section {
            z,
            areas: vec![0.0; surfaces.len()],
            ..Section::default()
        };
    }
    let x0 = all.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min) - 2.0;
    let x1 = all.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max) + 2.0;
    let y0 = all.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min) - 2.0;
    let y1 = all.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max) + 2.0;
    let nx = ((x1 - x0) / h) as usize + 1;
    let ny = ((y1 - y0) / h) as usize + 1;
    let mut count = vec![0u16; nx * ny];
    let mut areas = Vec::with_capacity(surfaces.len());
    for segs in &cut {
        let mut cells = 0usize;
        for j in 0..ny {
            let y = y0 + (j as f64 + 0.5) * h;
            let mut xs: Vec<f64> = segs
                .iter()
                .filter(|[a, b]| (a[1] < y) != (b[1] < y))
                .map(|[a, b]| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
                .collect();
            if xs.is_empty() {
                continue;
            }
            xs.sort_by(f64::total_cmp);
            for pair in xs.chunks_exact(2) {
                let c0 = ((pair[0] - x0) / h - 0.5).ceil().max(0.0) as usize;
                let c1 = ((pair[1] - x0) / h - 0.5).floor();
                if c1 < 0.0 {
                    continue;
                }
                let c1 = (c1 as usize).min(nx - 1);
                for c in c0..=c1 {
                    count[j * nx + c] += 1;
                }
                if c1 + 1 > c0 {
                    cells += c1 + 1 - c0;
                }
            }
        }
        areas.push(cells as f64 * h * h);
    }
    let union = count.iter().filter(|&&c| c > 0).count() as f64 * h * h;
    let overlap = count.iter().filter(|&&c| c > 1).count() as f64 * h * h;
    let (hull_area, perimeter) = hull(&all);
    Section {
        z,
        hull: hull_area,
        hull_perimeter: perimeter,
        areas,
        union,
        overlap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cube_cut_through_its_middle_has_its_face_area() {
        // A closed 10 mm cube.
        let v = vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
            [0.0, 0.0, 10.0],
            [10.0, 0.0, 10.0],
            [10.0, 10.0, 10.0],
            [0.0, 10.0, 10.0],
        ];
        let t = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        let cube = Surface {
            vertices: v,
            triangles: t,
        };
        let s = section(&[&cube], 5.0, 0.25);
        assert!((s.areas[0] - 100.0).abs() < 1.0, "{}", s.areas[0]);
        assert!((s.hull - 100.0).abs() < 1e-9);
        assert!((s.hull_perimeter - 40.0).abs() < 1e-9);
        assert!(s.void().abs() < 1.0);
    }
}
