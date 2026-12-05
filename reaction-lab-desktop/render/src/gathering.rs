use std::f64::consts::PI;

use glam::DVec3;

use crate::bench_bounds::BenchBounds;
use crate::bench_layout::BenchLayout;
use crate::bench_spot::BenchSpot;
use crate::blocked_stretch::BlockedStretch;
use crate::bounding_sphere::BoundingSphere;
use crate::gathering_slot::GatheringSlot;
use crate::packed_sphere::PackedSphere;
use crate::three_math::{distance_between, dot_of, normalized, scaled_down};

#[derive(Clone, Debug)]
pub(crate) struct Gathering {
    pub(crate) meeting: DVec3,
    pub(crate) center_by_unit_id: Vec<(String, DVec3)>,
}

impl Gathering {
    const PACKING: f64 = 0.72;
    const RING_LIMIT: usize = 6;
    const RING_START_RADIANS: f64 = (7.0 * PI) / 6.0;
    const HOVER_CLEARANCE: f64 = 0.35;
    const DIRECTION_SLACK: f64 = 0.3;
    const MAX_TRADING_PASSES: usize = 12;
    const TRADING_TOLERANCE: f64 = 1e-6;
    const PACKING_DIRECTION_COUNT: usize = 64;

    pub(crate) fn of(layout: &BenchLayout, unit_ids: &[String]) -> Self {
        let spots = Self::bench_spots_of(layout, unit_ids);
        let mut meeting = Self::meeting_floor_of(layout, &spots);

        meeting.y = Self::hover_height_of(&Self::slots_for(&spots, meeting));

        let slots = Self::slots_for(&spots, meeting);

        meeting.y = Self::hover_height_of(&slots);

        Self { meeting, center_by_unit_id: Self::centers_around(meeting, &slots) }
    }

    pub(crate) fn slot_centers_around(
        meeting: DVec3,
        layout: &BenchLayout,
        unit_ids: &[String],
    ) -> Vec<(String, DVec3)> {
        Self::centers_around(meeting, &Self::slots_for(&Self::bench_spots_of(layout, unit_ids), meeting))
    }

    pub(crate) fn center_of(&self, unit_id: &str) -> Option<DVec3> {
        Self::center_in(&self.center_by_unit_id, unit_id)
    }

    pub(crate) fn center_in(centers: &[(String, DVec3)], unit_id: &str) -> Option<DVec3> {
        centers.iter().find(|(candidate, _)| candidate == unit_id).map(|(_, center)| *center)
    }

    pub(crate) fn bounds_with(&self, before: &BenchLayout, after: &BenchLayout) -> BenchBounds {
        let mut bounds = before.bounds.union(&after.bounds);

        for (unit_id, center) in &self.center_by_unit_id {
            let radius = before.unit_named(unit_id).map_or(0.0, |unit| unit.radius);
            let mut gathered = BenchBounds::EMPTY;

            gathered.expand_by_point(*center - radius);
            gathered.expand_by_point(*center + radius);
            bounds = bounds.union(&gathered);
        }

        bounds
    }

    pub(crate) fn gathered_sphere(&self, before: &BenchLayout) -> BoundingSphere {
        let mut sphere = BoundingSphere { center: self.meeting, radius: 0.0 };

        for (unit_id, center) in &self.center_by_unit_id {
            let unit_radius = before.unit_named(unit_id).map_or(0.0, |unit| unit.radius);

            sphere.radius = sphere.radius.max(distance_between(*center, sphere.center) + unit_radius);
        }

        sphere
    }

    fn bench_spots_of(layout: &BenchLayout, unit_ids: &[String]) -> Vec<BenchSpot> {
        let mut spots: Vec<BenchSpot> = unit_ids
            .iter()
            .filter_map(|unit_id| {
                let unit = layout.unit_named(unit_id)?;

                Some(BenchSpot {
                    unit_id: unit_id.clone(),
                    sphere: BoundingSphere { center: unit.center, radius: unit.radius },
                })
            })
            .collect();

        spots.sort_by(|first, second| first.sphere.center.x.total_cmp(&second.sphere.center.x));

        spots
    }

    fn slots_for(spots: &[BenchSpot], meeting: DVec3) -> Vec<GatheringSlot> {
        let ringed = spots.len() <= Self::RING_LIMIT;
        let mut offsets = if ringed { Self::ring_offsets_of(spots) } else { Self::packed_offsets_of(spots, meeting) };
        let mut pass = 0;

        while pass < Self::MAX_TRADING_PASSES && Self::trading_pass(spots, &mut offsets, meeting, !ringed) {
            pass += 1;
        }

        spots
            .iter()
            .zip(offsets)
            .map(|(spot, offset)| GatheringSlot { unit_id: spot.unit_id.clone(), radius: spot.sphere.radius, offset })
            .collect()
    }

    fn ring_offsets_of(spots: &[BenchSpot]) -> Vec<DVec3> {
        let count = spots.len();

        if count <= 1 {
            return vec![DVec3::ZERO; count];
        }

        let mut radii: Vec<f64> = spots.iter().map(|spot| spot.sphere.radius).collect();

        radii.sort_by(|first, second| second.total_cmp(first));

        let ring_radius = (Self::PACKING * (radii[0] + radii[1])) / (2.0 * (PI / count as f64).sin());
        let mut offsets: Vec<DVec3> = (0..count)
            .map(|index| {
                let angle = if count == 2 {
                    PI * (1.0 - index as f64)
                } else {
                    Self::RING_START_RADIANS + (index as f64 * 2.0 * PI) / count as f64
                };

                DVec3::new(angle.cos() * ring_radius, angle.sin() * ring_radius, 0.0)
            })
            .collect();

        offsets.sort_by(|first, second| first.x.total_cmp(&second.x));

        offsets
    }

    fn packed_offsets_of(spots: &[BenchSpot], meeting: DVec3) -> Vec<DVec3> {
        let directions = Self::fibonacci_directions();
        let mut order: Vec<usize> = (0..spots.len()).collect();
        let mut offsets = vec![DVec3::ZERO; spots.len()];
        let mut placed: Vec<PackedSphere> = Vec::new();

        order.sort_by(|&first, &second| {
            spots[second].sphere.radius.total_cmp(&spots[first].sphere.radius).then(first.cmp(&second))
        });

        for index in order {
            let sphere = spots[index].sphere;
            let mut homeward = sphere.center - meeting;

            homeward.y = 0.0;

            let homeward = normalized(homeward);

            offsets[index] = if placed.is_empty() {
                DVec3::ZERO
            } else {
                Self::nearest_fit_of(&directions, sphere.radius, homeward, &placed)
            };
            placed.push(PackedSphere { offset: offsets[index], radius: sphere.radius });
        }

        offsets
    }

    fn nearest_fit_of(directions: &[DVec3], radius: f64, homeward: DVec3, placed: &[PackedSphere]) -> DVec3 {
        let reaches: Vec<f64> =
            directions.iter().map(|&direction| Self::nearest_reach_along(direction, radius, placed)).collect();
        let nearest = reaches.iter().fold(f64::INFINITY, |least, &reach| least.min(reach));
        let mut chosen = 0;
        let mut best_alignment = f64::NEG_INFINITY;

        for (index, &direction) in directions.iter().enumerate() {
            let alignment = dot_of(direction, homeward);

            if reaches[index] <= nearest + Self::DIRECTION_SLACK && alignment > best_alignment {
                best_alignment = alignment;
                chosen = index;
            }
        }

        directions[chosen] * reaches[chosen]
    }

    fn nearest_reach_along(direction: DVec3, radius: f64, placed: &[PackedSphere]) -> f64 {
        let mut blocked: Vec<BlockedStretch> =
            placed.iter().filter_map(|sphere| Self::blocked_stretch_of(direction, radius, sphere)).collect();
        let mut reach: f64 = 0.0;

        blocked.sort_by(|first, second| first.from.total_cmp(&second.from));

        for stretch in blocked {
            if stretch.from > reach {
                break;
            }

            reach = reach.max(stretch.to);
        }

        reach
    }

    fn blocked_stretch_of(direction: DVec3, radius: f64, sphere: &PackedSphere) -> Option<BlockedStretch> {
        let gap = Self::PACKING * (radius + sphere.radius);
        let along = dot_of(direction, sphere.offset);
        let offset = sphere.offset;
        let discriminant =
            along * along - (offset.x * offset.x + offset.y * offset.y + offset.z * offset.z) + gap * gap;

        if discriminant <= 0.0 {
            return None;
        }

        let half_width = discriminant.sqrt();

        (along + half_width > 0.0).then_some(BlockedStretch { from: along - half_width, to: along + half_width })
    }

    fn trading_pass(spots: &[BenchSpot], offsets: &mut [DVec3], meeting: DVec3, same_size_only: bool) -> bool {
        let mut traded = false;

        for first in 0..spots.len() {
            for second in first + 1..spots.len() {
                let same_size = spots[first].sphere.radius == spots[second].sphere.radius;

                traded = ((!same_size_only || same_size)
                    && Self::trade_if_shorter(spots, offsets, meeting, first, second))
                    || traded;
            }
        }

        traded
    }

    fn trade_if_shorter(
        spots: &[BenchSpot],
        offsets: &mut [DVec3],
        meeting: DVec3,
        first: usize,
        second: usize,
    ) -> bool {
        let kept = Self::way_length(&spots[first], offsets[first], meeting)
            + Self::way_length(&spots[second], offsets[second], meeting);
        let traded = Self::way_length(&spots[first], offsets[second], meeting)
            + Self::way_length(&spots[second], offsets[first], meeting);

        if traded >= kept - Self::TRADING_TOLERANCE {
            return false;
        }

        offsets.swap(first, second);

        true
    }

    fn way_length(spot: &BenchSpot, offset: DVec3, meeting: DVec3) -> f64 {
        distance_between(meeting + offset, spot.sphere.center)
    }

    fn hover_height_of(slots: &[GatheringSlot]) -> f64 {
        slots.iter().fold(0.0, |height: f64, slot| height.max(slot.radius + Self::HOVER_CLEARANCE - slot.offset.y))
    }

    fn centers_around(meeting: DVec3, slots: &[GatheringSlot]) -> Vec<(String, DVec3)> {
        slots.iter().map(|slot| (slot.unit_id.clone(), meeting + slot.offset)).collect()
    }

    fn meeting_floor_of(layout: &BenchLayout, spots: &[BenchSpot]) -> DVec3 {
        let mut floor = if spots.is_empty() {
            layout.bounds.center()
        } else {
            scaled_down(spots.iter().fold(DVec3::ZERO, |sum, spot| sum + spot.sphere.center), spots.len() as f64)
        };

        floor.y = 0.0;

        floor
    }

    fn fibonacci_directions() -> Vec<DVec3> {
        let golden_angle_radians = PI * (3.0 - 5.0_f64.sqrt());
        let count = Self::PACKING_DIRECTION_COUNT as f64;

        (0..Self::PACKING_DIRECTION_COUNT)
            .map(|index| {
                let height = 1.0 - (2.0 * (index as f64 + 0.5)) / count;
                let across = (1.0 - height * height).sqrt();
                let angle = index as f64 * golden_angle_radians;

                DVec3::new(angle.cos() * across, height, angle.sin() * across)
            })
            .collect()
    }
}
