//! Pictures of a measured state for the measurements of `tissue_muscles.rs`:
//! triangles drawn with a depth buffer in a parallel projection, shaded by
//! the angle between each triangle and the line of sight, with points and
//! lines drawn over them. The result is written as a binary PPM image (any
//! image tool converts it; `ffmpeg -i a.ppm a.png`). Nothing is smoothed or
//! hidden: what is drawn is the triangles as they are.

use std::io::Write as _;
use std::path::Path;

use nalgebra::Vector3;

/// What a picture shows, in world coordinates (metres).
#[derive(Default)]
pub struct Scene {
    /// Triangles and their colours.
    pub triangles: Vec<([Vector3<f64>; 3], [u8; 3])>,
    /// Points drawn as squares over the triangles: centre, colour, half
    /// width in pixels.
    pub dots: Vec<(Vector3<f64>, [u8; 3], i64)>,
    /// Lines drawn over the triangles.
    pub lines: Vec<(Vector3<f64>, Vector3<f64>, [u8; 3])>,
    /// Points the picture is fitted to, with a margin of a quarter of their
    /// extent; all triangles when empty.
    pub focus: Vec<Vector3<f64>>,
}

impl Scene {
    /// Adds a triangle mesh in one colour.
    pub fn mesh(&mut self, vertices: &[Vector3<f64>], triangles: &[[u32; 3]], colour: [u8; 3]) {
        for corners in triangles {
            let [a, b, c] = corners.map(|corner| corner as usize);
            if let (Some(&pa), Some(&pb), Some(&pc)) =
                (vertices.get(a), vertices.get(b), vertices.get(c))
            {
                self.triangles.push(([pa, pb, pc], colour));
            }
        }
    }
}

/// Draws `scene` looking along `view` with `up` towards the top of the
/// picture, `size` pixels wide and high, fitted to the triangles, and writes
/// it to `path`.
pub fn draw(
    scene: &Scene,
    view: &Vector3<f64>,
    up: &Vector3<f64>,
    size: (usize, usize),
    path: &Path,
) -> std::io::Result<()> {
    let forward = view.normalize();
    let right = forward.cross(up).normalize();
    let top = right.cross(&forward);
    let (width, height) = size;
    let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let fitted: Vec<&Vector3<f64>> = if scene.focus.is_empty() {
        scene
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners)
            .collect()
    } else {
        scene.focus.iter().collect()
    };
    for point in fitted {
        let (x, y) = (point.dot(&right), point.dot(&top));
        low = [low[0].min(x), low[1].min(y)];
        high = [high[0].max(x), high[1].max(y)];
    }
    if !scene.focus.is_empty() {
        for axis in 0..2 {
            let margin = 0.25 * (high[axis] - low[axis]);
            low[axis] -= margin;
            high[axis] += margin;
        }
    }
    let scale = 0.95 * (width as f64 / (high[0] - low[0])).min(height as f64 / (high[1] - low[1]));
    let middle = [0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1])];
    let project = |point: &Vector3<f64>| {
        (
            0.5 * width as f64 + (point.dot(&right) - middle[0]) * scale,
            0.5 * height as f64 - (point.dot(&top) - middle[1]) * scale,
            point.dot(&forward),
        )
    };
    let mut depth = vec![f64::INFINITY; width * height];
    let mut image = vec![255_u8; 3 * width * height];
    for (corners, colour) in &scene.triangles {
        let normal = (corners[1] - corners[0]).cross(&(corners[2] - corners[0]));
        let Some(normal) = normal.try_normalize(1e-18) else {
            continue;
        };
        let light = 0.3 + 0.7 * normal.dot(&forward).abs();
        let shade = colour.map(|c| (f64::from(c) * light).round().clamp(0.0, 255.0) as u8);
        let [a, b, c] = corners.map(|corner| project(&corner));
        let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
        if area.abs() < 1e-12 {
            continue;
        }
        let (x0, x1) = (
            a.0.min(b.0).min(c.0).floor().max(0.0),
            a.0.max(b.0).max(c.0).ceil(),
        );
        let (y0, y1) = (
            a.1.min(b.1).min(c.1).floor().max(0.0),
            a.1.max(b.1).max(c.1).ceil(),
        );
        let (x1, y1) = (x1.min(width as f64 - 1.0), y1.min(height as f64 - 1.0));
        let mut y = y0;
        while y <= y1 {
            let mut x = x0;
            while x <= x1 {
                let (px, py) = (x + 0.5, y + 0.5);
                let wa = ((b.0 - px) * (c.1 - py) - (c.0 - px) * (b.1 - py)) / area;
                let wb = ((c.0 - px) * (a.1 - py) - (a.0 - px) * (c.1 - py)) / area;
                let wc = 1.0 - wa - wb;
                if wa >= 0.0 && wb >= 0.0 && wc >= 0.0 {
                    let z = wa * a.2 + wb * b.2 + wc * c.2;
                    let slot = y as usize * width + x as usize;
                    if z < depth[slot] {
                        depth[slot] = z;
                        image[3 * slot..3 * slot + 3].copy_from_slice(&shade);
                    }
                }
                x += 1.0;
            }
            y += 1.0;
        }
    }
    let mut put = |x: i64, y: i64, colour: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            let slot = y as usize * width + x as usize;
            image[3 * slot..3 * slot + 3].copy_from_slice(&colour);
        }
    };
    for (from, to, colour) in &scene.lines {
        let (a, b) = (project(from), project(to));
        let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as i64).max(1);
        for step in 0..=steps {
            let share = step as f64 / steps as f64;
            let (x, y) = (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                put(x as i64 + dx, y as i64 + dy, *colour);
            }
        }
    }
    for (centre, colour, half) in &scene.dots {
        let (x, y, _) = project(centre);
        for dy in -half..=*half {
            for dx in -half..=*half {
                put(x as i64 + dx, y as i64 + dy, *colour);
            }
        }
    }
    let mut file = std::fs::File::create(path)?;
    write!(file, "P6\n{width} {height}\n255\n")?;
    file.write_all(&image)
}
