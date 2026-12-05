use std::collections::HashMap;

use glam::{DVec3, Vec4};

use crate::bench_layout::BenchLayout;
use crate::cylinder_transform::cylinder_between;
use crate::hull_instance::HullInstance;
use crate::outlined_bond::OutlinedBond;

pub(crate) struct SelectionOutline {
    pub(crate) sphere_hulls: Vec<Vec4>,
    pub(crate) cylinder_hulls: Vec<HullInstance>,
}

impl SelectionOutline {
    pub(crate) fn of(
        layout: &BenchLayout,
        outlined_bonds: &[OutlinedBond],
        level_by_unit_id: &HashMap<String, f64>,
        thickness: f64,
    ) -> Self {
        let mut outline = Self { sphere_hulls: Vec::new(), cylinder_hulls: Vec::new() };
        let highlight_level_of = |unit_index: usize| {
            level_by_unit_id.get(&layout.units[unit_index].id).copied().filter(|level| *level != 0.0)
        };

        for atom in &layout.atoms {
            if let Some(level) = highlight_level_of(atom.unit_index) {
                outline.sphere_hulls.push(Self::sphere_hull(atom.position, atom.radius + thickness * level));
            }
        }

        for bond in outlined_bonds {
            let Some(level) = highlight_level_of(bond.unit_index) else {
                continue;
            };
            let growth = thickness * level;

            for piece in &bond.pieces {
                if piece.start == piece.end {
                    outline.sphere_hulls.push(Self::sphere_hull(piece.start, piece.radius + growth));
                } else {
                    outline.cylinder_hulls.push(HullInstance::new(cylinder_between(
                        piece.start,
                        piece.end,
                        piece.radius + growth,
                    )));
                }
            }
        }

        outline
    }

    fn sphere_hull(center: DVec3, radius: f64) -> Vec4 {
        center.as_vec3().extend(radius as f32)
    }
}
