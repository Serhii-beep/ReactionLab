use glam::{DQuat, DVec3};

use crate::three_math::normalized_turn;

pub(crate) struct BestFitRotation {
    horn: [f64; 16],
}

impl BestFitRotation {
    const SQUARINGS: usize = 20;
    const CONTINUING_ITERATIONS: usize = 30;
    const IDENTITY_COLUMN_SHARE: f64 = 1e-6;

    pub(crate) fn between(from: &[DVec3], onto: &[DVec3]) -> DQuat {
        let mut fit = Self::shifted(from, onto);

        for _ in 0..Self::SQUARINGS {
            fit.square();
        }

        fit.longest_column()
    }

    pub(crate) fn continued(from: &[DVec3], onto: &[DVec3], previous: DQuat) -> DQuat {
        let fit = Self::shifted(from, onto);
        let mut turn = [previous.w, previous.x, previous.y, previous.z];

        for _ in 0..Self::CONTINUING_ITERATIONS {
            let mut multiplied = [0.0; 4];
            let mut squared_length = 0.0;

            for (row, value) in multiplied.iter_mut().enumerate() {
                let mut sum = 0.0;

                for (column, component) in turn.iter().enumerate() {
                    sum += fit.horn[row * 4 + column] * component;
                }

                *value = sum;
                squared_length += sum * sum;
            }

            if squared_length == 0.0 {
                continue;
            }

            let length = f64::sqrt(squared_length);

            for (component, value) in turn.iter_mut().zip(multiplied) {
                *component = value / length;
            }
        }

        DQuat::from_xyzw(turn[1], turn[2], turn[3], turn[0])
    }

    fn shifted(from: &[DVec3], onto: &[DVec3]) -> Self {
        let mut correlation = [0.0; 9];

        for (offset, matching) in from.iter().zip(onto) {
            correlation[0] += offset.x * matching.x;
            correlation[1] += offset.x * matching.y;
            correlation[2] += offset.x * matching.z;
            correlation[3] += offset.y * matching.x;
            correlation[4] += offset.y * matching.y;
            correlation[5] += offset.y * matching.z;
            correlation[6] += offset.z * matching.x;
            correlation[7] += offset.z * matching.y;
            correlation[8] += offset.z * matching.z;
        }

        let [xx, xy, xz, yx, yy, yz, zx, zy, zz] = correlation;
        let mut fit = Self { horn: [0.0; 16] };

        fit.set_symmetric(0, 0, xx + yy + zz);
        fit.set_symmetric(0, 1, yz - zy);
        fit.set_symmetric(0, 2, zx - xz);
        fit.set_symmetric(0, 3, xy - yx);
        fit.set_symmetric(1, 1, xx - yy - zz);
        fit.set_symmetric(1, 2, xy + yx);
        fit.set_symmetric(1, 3, zx + xz);
        fit.set_symmetric(2, 2, -xx + yy - zz);
        fit.set_symmetric(2, 3, yz + zy);
        fit.set_symmetric(3, 3, -xx - yy + zz);

        let norm = fit.horn.iter().fold(0.0, |sum, entry| sum + entry * entry).sqrt();

        for diagonal in [0, 5, 10, 15] {
            fit.horn[diagonal] += norm;
        }

        fit
    }

    fn set_symmetric(&mut self, row: usize, column: usize, value: f64) {
        self.horn[row * 4 + column] = value;
        self.horn[column * 4 + row] = value;
    }

    fn square(&mut self) {
        let mut square = [0.0; 16];
        let mut largest: f64 = 0.0;

        for row in 0..4 {
            for column in 0..4 {
                let mut sum = 0.0;

                for inner in 0..4 {
                    sum += self.horn[row * 4 + inner] * self.horn[inner * 4 + column];
                }

                square[row * 4 + column] = sum;
                largest = largest.max(sum.abs());
            }
        }

        for (entry, value) in self.horn.iter_mut().zip(square) {
            *entry = if largest > 0.0 { value / largest } else { 0.0 };
        }
    }

    fn longest_column(&self) -> DQuat {
        let mut longest_column = 0;
        let mut longest_squared = -1.0;

        for column in 0..4 {
            let squared = (0..4).fold(0.0, |sum, row| sum + self.horn[row * 4 + column] * self.horn[row * 4 + column]);

            if squared > longest_squared {
                longest_squared = squared;
                longest_column = column;
            }
        }

        let identity_squared = (0..4).fold(0.0, |sum, row| sum + self.horn[row * 4] * self.horn[row * 4]);

        if identity_squared > Self::IDENTITY_COLUMN_SHARE * longest_squared {
            longest_column = 0;
        }

        normalized_turn(DQuat::from_xyzw(
            self.horn[4 + longest_column],
            self.horn[8 + longest_column],
            self.horn[12 + longest_column],
            self.horn[longest_column],
        ))
    }
}
