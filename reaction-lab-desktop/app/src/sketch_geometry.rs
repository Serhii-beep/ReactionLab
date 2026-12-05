use reaction_lab_render::BestFitRotation;
use reaction_lab_render::glam::{DQuat, DVec3};

use crate::molecule_sketch::MoleculeSketch;
use crate::placed_point_group::PlacedPointGroup;
use crate::placed_sketch::PlacedSketch;
use crate::point_group_description::PointGroupDescription;
use crate::sketch_alignment::SketchAlignment;
use crate::sketch_description::SketchDescription;

pub(crate) struct SketchGeometry;

impl SketchGeometry {
    const FALLBACK_SPACING: f64 = 1.4;

    pub(crate) fn place(
        sketch: &MoleculeSketch,
        description: SketchDescription,
        previous: Option<&PlacedSketch>,
    ) -> PlacedSketch {
        let computed = Self::vectors_of(description.positions_angstroms.as_deref());

        if computed.len() != sketch.atoms.len() {
            return PlacedSketch {
                positions: Self::fallback_positions(sketch, previous),
                sketch: sketch.clone(),
                description,
                open_valence_positions: Vec::new(),
                open_valence_owners: Vec::new(),
                point_group: None,
            };
        }

        let alignment = Self::alignment_onto(sketch, &computed, previous);

        PlacedSketch {
            positions: computed.iter().map(|position| alignment.place(*position)).collect(),
            open_valence_positions: Self::vectors_of(description.open_valence_positions_angstroms.as_deref())
                .into_iter()
                .map(|position| alignment.place(position))
                .collect(),
            open_valence_owners: description.open_valence_owners.clone().unwrap_or_default(),
            point_group: description.point_group.as_ref().map(|group| Self::placed_point_group(group, &alignment)),
            sketch: sketch.clone(),
            description,
        }
    }

    fn vectors_of(flattened: Option<&[f64]>) -> Vec<DVec3> {
        flattened.unwrap_or_default().as_chunks::<3>().0.iter().map(|[x, y, z]| DVec3::new(*x, *y, *z)).collect()
    }

    fn alignment_onto(sketch: &MoleculeSketch, computed: &[DVec3], previous: Option<&PlacedSketch>) -> SketchAlignment {
        let unaligned =
            SketchAlignment { rotation: DQuat::IDENTITY, from: Self::centroid_of(computed), onto: DVec3::ZERO };
        let Some(previous) = previous else {
            return unaligned;
        };
        let shared: Vec<(usize, usize)> = sketch
            .atoms
            .iter()
            .enumerate()
            .filter_map(|(index, atom)| {
                let previous_index = previous.sketch.index_of_key(atom.key)?;

                (previous_index < previous.positions.len()).then_some((index, previous_index))
            })
            .collect();

        if shared.is_empty() {
            return unaligned;
        }

        let from = Self::centroid_of(&shared.iter().map(|(index, _)| computed[*index]).collect::<Vec<_>>());
        let onto = Self::centroid_of(
            &shared.iter().map(|(_, previous_index)| previous.positions[*previous_index]).collect::<Vec<_>>(),
        );
        let rotation = if shared.len() < 2 {
            DQuat::IDENTITY
        } else {
            BestFitRotation::between(
                &shared.iter().map(|(index, _)| computed[*index] - from).collect::<Vec<_>>(),
                &shared
                    .iter()
                    .map(|(_, previous_index)| previous.positions[*previous_index] - onto)
                    .collect::<Vec<_>>(),
            )
        };

        SketchAlignment { rotation, from, onto }
    }

    fn placed_point_group(group: &PointGroupDescription, alignment: &SketchAlignment) -> PlacedPointGroup {
        let vector = |components: &[f64]| {
            DVec3::new(
                components.first().copied().unwrap_or(0.0),
                components.get(1).copied().unwrap_or(0.0),
                components.get(2).copied().unwrap_or(0.0),
            )
        };

        PlacedPointGroup {
            schoenflies: group.schoenflies.clone(),
            center: alignment.place(vector(&group.center_angstroms)),
            axes: group
                .rotation_axes
                .iter()
                .map(|axis| (alignment.rotation * vector(&axis.direction), axis.order))
                .collect(),
            plane_normals: group.mirror_planes.iter().map(|plane| alignment.rotation * vector(&plane.normal)).collect(),
            inversion_center: group.has_inversion_center,
        }
    }

    fn fallback_positions(sketch: &MoleculeSketch, previous: Option<&PlacedSketch>) -> Vec<DVec3> {
        let mut positions: Vec<DVec3> = Vec::new();

        for (index, atom) in sketch.atoms.iter().enumerate() {
            let known = previous.and_then(|previous| {
                previous
                    .sketch
                    .index_of_key(atom.key)
                    .and_then(|previous_index| previous.positions.get(previous_index).copied())
            });
            let neighbor = sketch.bonds.iter().find(|bond| bond.to == index && bond.from < index).map(|bond| bond.from);
            let position = known.unwrap_or_else(|| match neighbor {
                None => DVec3::new(index as f64 * Self::FALLBACK_SPACING, 0.0, 0.0),
                Some(neighbor) => {
                    let angle = index as f64;

                    positions[neighbor]
                        + DVec3::new(Self::FALLBACK_SPACING * angle.cos(), Self::FALLBACK_SPACING * angle.sin(), 0.0)
                }
            });

            positions.push(position);
        }

        positions
    }

    fn centroid_of(positions: &[DVec3]) -> DVec3 {
        if positions.is_empty() {
            return DVec3::ZERO;
        }

        positions.iter().fold(DVec3::ZERO, |sum, position| sum + *position) / positions.len() as f64
    }
}
