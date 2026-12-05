use std::f64::consts::TAU;

use glam::DVec3;

pub(crate) struct MeshGeometry {
    pub(crate) vertices: Vec<[f32; 6]>,
    pub(crate) indices: Vec<u16>,
}

impl MeshGeometry {
    pub(crate) fn cylinder(radial_segments: u16, open_ended: bool) -> Self {
        let mut mesh = Self { vertices: Vec::new(), indices: Vec::new() };
        let rings: Vec<Vec<u16>> = (0..=1)
            .map(|ring| {
                (0..=radial_segments)
                    .map(|segment| {
                        let (sin, cos) = Self::around(segment, radial_segments);

                        mesh.push(DVec3::new(sin, 0.5 - f64::from(ring), cos), DVec3::new(sin, 0.0, cos).normalize())
                    })
                    .collect()
            })
            .collect();

        for segment in 0..usize::from(radial_segments) {
            let (upper, lower) = (rings[0][segment], rings[1][segment]);
            let (lower_next, upper_next) = (rings[1][segment + 1], rings[0][segment + 1]);

            mesh.indices.extend([upper, lower, upper_next, lower, lower_next, upper_next]);
        }

        if !open_ended {
            mesh.cap(radial_segments, 1.0);
            mesh.cap(radial_segments, -1.0);
        }

        mesh
    }

    pub(crate) fn circle(segments: u16) -> Self {
        let mut mesh = Self { vertices: Vec::new(), indices: Vec::new() };
        let facing = DVec3::Z;

        mesh.push(DVec3::ZERO, facing);

        for segment in 0..=segments {
            let angle = f64::from(segment) / f64::from(segments) * TAU;

            mesh.push(DVec3::new(angle.cos(), angle.sin(), 0.0), facing);
        }

        for segment in 1..=segments {
            mesh.indices.extend([segment, segment + 1, 0]);
        }

        mesh
    }

    pub(crate) fn sphere(width_segments: u16, height_segments: u16) -> Self {
        let mut mesh = Self { vertices: Vec::new(), indices: Vec::new() };
        let mut grid: Vec<Vec<u16>> = Vec::new();

        for row in 0..=height_segments {
            let polar = f64::from(row) / f64::from(height_segments) * std::f64::consts::PI;
            let ring = (0..=width_segments)
                .map(|column| {
                    let azimuth = f64::from(column) / f64::from(width_segments) * TAU;
                    let point = DVec3::new(-azimuth.cos() * polar.sin(), polar.cos(), azimuth.sin() * polar.sin());

                    mesh.push(point, point.normalize_or_zero())
                })
                .collect();

            grid.push(ring);
        }

        for row in 0..usize::from(height_segments) {
            for column in 0..usize::from(width_segments) {
                let (a, b) = (grid[row][column + 1], grid[row][column]);
                let (c, d) = (grid[row + 1][column], grid[row + 1][column + 1]);

                if row != 0 {
                    mesh.indices.extend([a, b, d]);
                }

                if row != usize::from(height_segments) - 1 {
                    mesh.indices.extend([b, c, d]);
                }
            }
        }

        mesh
    }

    fn cap(&mut self, radial_segments: u16, sign: f64) {
        let centers = self.vertices.len() as u16;
        let up = DVec3::new(0.0, sign, 0.0);

        for _ in 0..radial_segments {
            self.push(up * 0.5, up);
        }

        let rim = self.vertices.len() as u16;

        for segment in 0..=radial_segments {
            let (sin, cos) = Self::around(segment, radial_segments);

            self.push(DVec3::new(sin, sign * 0.5, cos), up);
        }

        for segment in 0..radial_segments {
            let (center, edge) = (centers + segment, rim + segment);

            if sign > 0.0 {
                self.indices.extend([edge, edge + 1, center]);
            } else {
                self.indices.extend([edge + 1, edge, center]);
            }
        }
    }

    fn around(segment: u16, segments: u16) -> (f64, f64) {
        let angle = f64::from(segment) / f64::from(segments) * TAU;

        (angle.sin(), angle.cos())
    }

    fn push(&mut self, position: DVec3, normal: DVec3) -> u16 {
        let index = self.vertices.len() as u16;

        self.vertices.push([
            position.x as f32,
            position.y as f32,
            position.z as f32,
            normal.x as f32,
            normal.y as f32,
            normal.z as f32,
        ]);

        index
    }
}
