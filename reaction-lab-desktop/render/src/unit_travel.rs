use glam::DVec3;

use crate::bench_layout::BenchLayout;
use crate::moving_place::MovingPlace;
use crate::moving_point::MovingPoint;
use crate::three_math::lerped;
use crate::unit_travel_plan::UnitTravelPlan;

#[derive(Clone, Debug)]
pub(crate) struct UnitTravel {
    pub(crate) unit_index: usize,
    pub(crate) plan: UnitTravelPlan,
    pub(crate) points: Vec<MovingPoint>,
}

impl UnitTravel {
    pub(crate) fn all_of(layout: &BenchLayout, plan_for: impl Fn(&str, DVec3) -> Option<UnitTravelPlan>) -> Vec<Self> {
        layout
            .units
            .iter()
            .enumerate()
            .filter_map(|(unit_index, unit)| {
                let plan = plan_for(&unit.id, unit.center)?;

                Some(Self { unit_index, plan, points: Self::moving_points_of(layout, unit_index) })
            })
            .collect()
    }

    pub(crate) fn pose_all(travels: &[Self], layout: &mut BenchLayout, travel_progress: f64) {
        for travel in travels {
            let shift = lerped(travel.plan.from_shift, travel.plan.to_shift, travel_progress);

            for point in &travel.points {
                let live = point.resting + shift;

                match point.place {
                    MovingPlace::UnitCenter(unit) => layout.units[unit].center = live,
                    MovingPlace::Atom(atom) => layout.atoms[atom].position = live,
                    MovingPlace::BondSide(bond) => layout.bonds[bond].side_point = live,
                }
            }
        }
    }

    pub(crate) fn positions_at_pose(travels: &[Self], atom_count: usize, travel_progress: f64) -> Vec<Option<DVec3>> {
        let mut positions = vec![None; atom_count];

        for travel in travels {
            let shift = lerped(travel.plan.from_shift, travel.plan.to_shift, travel_progress);

            for point in &travel.points {
                if let MovingPlace::Atom(atom) = point.place {
                    positions[atom] = Some(point.resting + shift);
                }
            }
        }

        positions
    }

    fn moving_points_of(layout: &BenchLayout, unit_index: usize) -> Vec<MovingPoint> {
        let mut points =
            vec![MovingPoint { place: MovingPlace::UnitCenter(unit_index), resting: layout.units[unit_index].center }];

        for (index, atom) in layout.atoms.iter().enumerate() {
            if atom.unit_index == unit_index {
                points.push(MovingPoint { place: MovingPlace::Atom(index), resting: atom.position });
            }
        }

        for (index, bond) in layout.bonds.iter().enumerate() {
            if layout.atoms[bond.from].unit_index == unit_index {
                points.push(MovingPoint { place: MovingPlace::BondSide(index), resting: bond.side_point });
            }
        }

        points
    }
}
