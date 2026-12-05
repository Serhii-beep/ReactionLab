use glam::DVec3;

use crate::bench_layout::BenchLayout;
use crate::bond_from_atom::BondFromAtom;
use crate::charged_ion::ChargedIon;
use crate::label_glyph_layout::LabelGlyphLayout;
use crate::label_halo::LabelHalo;
use crate::label_ink::LabelInk;
use crate::label_placement::LabelPlacement;
use crate::orbit_controls::OrbitControls;
use crate::scene_camera::SceneCamera;
use crate::screen_projection::projected_radius;

pub(crate) struct AtomLabels {
    symbol_layouts: Vec<Option<&'static LabelGlyphLayout>>,
    ions: Vec<ChargedIon>,
    charge_layouts: Vec<Option<&'static LabelGlyphLayout>>,
}

impl AtomLabels {
    const MIN_PIXELS: f64 = 12.0;
    const SIZE_FACTOR: f64 = 1.1;
    const SURFACE_OFFSET: f64 = 1.02;
    const FOOTPRINT: f64 = 0.6;
    const STICK_RADIUS: f64 = 0.1;
    const STICK_STRENGTH: f64 = 0.5;
    const RAMP: f64 = 0.1;
    const CHARGE_SIZE_SHARE: f64 = 0.68;
    const CHARGE_RIM_SHARE: f64 = 0.78;
    const CHARGE_HALO_SHARE: f64 = 0.09;
    const MINUS: char = '\u{2212}';

    pub(crate) fn of(layout: &BenchLayout) -> Self {
        let ions = ChargedIon::all_of(&layout.atoms, 0);

        Self {
            symbol_layouts: layout.atoms.iter().map(|atom| LabelGlyphLayout::of(&atom.symbol)).collect(),
            charge_layouts: ions.iter().map(|ion| LabelGlyphLayout::of(&Self::charge_text(ion.charge))).collect(),
            ions,
        }
    }

    pub(crate) fn placements(
        &self,
        layout: &BenchLayout,
        camera: &SceneCamera,
        viewport_height: f64,
        ink: &LabelInk,
    ) -> Vec<LabelPlacement> {
        let eye = camera.position();
        let camera_up = camera.up();
        let camera_right = camera.right();
        let sticks_by_atom = Self::sticks_by_atom(layout);
        let mut placements = Vec::new();

        for ((atom, symbol_layout), bonds_from_atom) in
            layout.atoms.iter().zip(&self.symbol_layouts).zip(&sticks_by_atom)
        {
            let Some(symbol_layout) = symbol_layout else {
                continue;
            };
            let to_camera = eye - atom.position;
            let distance = to_camera.length();

            if !Self::readable(atom.radius, distance, viewport_height) {
                continue;
            }

            let to_camera = to_camera * (1.0 / distance);
            let origin = atom.position + to_camera * Self::surface_offset(atom.radius, bonds_from_atom, to_camera);

            placements.push(LabelPlacement::facing(
                symbol_layout,
                origin,
                camera,
                atom.radius,
                Self::SIZE_FACTOR,
                ink.for_atom(atom),
                None,
            ));
        }

        for (ion, charge_layout) in self.ions.iter().zip(&self.charge_layouts) {
            let Some(charge_layout) = charge_layout else {
                continue;
            };
            let center = ion.atoms.iter().fold(DVec3::ZERO, |sum, &index| sum + layout.atoms[index].position)
                * (1.0 / ion.atoms.len() as f64);
            let reach = ion.atoms.iter().fold(0.0, |reach: f64, &index| {
                reach.max(layout.atoms[index].position.distance(center) + layout.atoms[index].radius)
            });
            let largest_radius =
                ion.atoms.iter().fold(f64::NEG_INFINITY, |largest, &index| largest.max(layout.atoms[index].radius));
            let to_camera = eye - center;
            let distance = to_camera.length();

            if !Self::readable(largest_radius, distance, viewport_height) {
                continue;
            }

            let font_size = Self::SIZE_FACTOR * Self::CHARGE_SIZE_SHARE;
            let origin = center
                + camera_right * (reach * Self::CHARGE_RIM_SHARE)
                + camera_up * (reach * Self::CHARGE_RIM_SHARE)
                + to_camera * (1.0 / distance) * reach;

            placements.push(LabelPlacement::facing(
                charge_layout,
                origin,
                camera,
                largest_radius,
                font_size,
                ink.ground,
                Some(LabelHalo { width: Self::CHARGE_HALO_SHARE * font_size, color: ink.ground_halo() }),
            ));
        }

        placements
    }

    fn sticks_by_atom(layout: &BenchLayout) -> Vec<Vec<BondFromAtom>> {
        let mut sticks_by_atom: Vec<Vec<BondFromAtom>> = layout.atoms.iter().map(|_| Vec::new()).collect();

        for bond in layout.shown_bonds() {
            let direction = layout.atoms[bond.to].position - layout.atoms[bond.from].position;
            let length = direction.length();

            if length == 0.0 || bond.strength < Self::STICK_STRENGTH {
                continue;
            }

            let direction = direction * (1.0 / length);

            sticks_by_atom[bond.from].push(BondFromAtom { direction, half: length / 2.0 });
            sticks_by_atom[bond.to].push(BondFromAtom { direction: -direction, half: length / 2.0 });
        }

        sticks_by_atom
    }

    fn readable(radius: f64, distance: f64, viewport_height: f64) -> bool {
        projected_radius(radius, distance, OrbitControls::FIELD_OF_VIEW_DEGREES, viewport_height) >= Self::MIN_PIXELS
    }

    fn surface_offset(radius: f64, bonds_from_atom: &[BondFromAtom], to_camera: DVec3) -> f64 {
        let base = radius * Self::SURFACE_OFFSET;
        let clearance = Self::FOOTPRINT * radius + Self::STICK_RADIUS;
        let mut offset = base;

        for bond in bonds_from_atom {
            let along = bond.direction.dot(to_camera);

            if along <= 0.0 {
                continue;
            }

            let lateral = bond.half * (1.0 - along * along).sqrt();
            let weight = ((clearance + Self::RAMP - lateral) / Self::RAMP).clamp(0.0, 1.0);
            let reach = bond.half * along + Self::STICK_RADIUS;

            offset = offset.max(base + (reach - base) * weight);
        }

        offset
    }

    fn charge_text(charge: i32) -> String {
        let sign = if charge > 0 { '+' } else { Self::MINUS };

        if charge.abs() == 1 { sign.to_string() } else { format!("{}{sign}", charge.abs()) }
    }
}
