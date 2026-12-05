use std::cmp::Ordering;

use reaction_lab_render::glam::DVec3;

use crate::crystal_structure::CrystalStructure;
use crate::hole_set::HoleSet;
use crate::ion_count::IonCount;
use crate::ion_role::IonRole;
use crate::ionic_formula::IonicFormula;
use crate::lattice_ion::LatticeIon;
use crate::lattice_sites::LatticeSites;

pub(crate) struct CrystalLattice;

impl CrystalLattice {
    const SITES_PER_SLOT: f64 = 8.0;
    const DISTANCE_ROUNDING: f64 = 1e4;

    pub(crate) fn crystallite_of(
        formula: &IonicFormula,
        structure: CrystalStructure,
        unit_count: usize,
    ) -> Option<Vec<Vec<LatticeIon>>> {
        let step = Self::step_of(structure, Self::contact_angstrom_of(formula));
        let center = DVec3::new(step / 2.0, step / 2.0, step / 2.0);
        let (framework, holes) = Self::sites_of(structure, step, Self::reach_for(formula, unit_count), center);
        let (cation_sites, anion_sites) =
            if structure.framework_role() == IonRole::Anion { (holes, framework) } else { (framework, holes) };
        let mut sites = LatticeSites {
            cation_taken: vec![false; cation_sites.len()],
            anion_taken: vec![false; anion_sites.len()],
            cation_sites,
            anion_sites,
            taken_in_order: Vec::new(),
            center,
        };

        (0..unit_count).map(|_| Self::assign_unit(formula, &mut sites)).collect()
    }

    fn assign_unit(formula: &IonicFormula, sites: &mut LatticeSites) -> Option<Vec<LatticeIon>> {
        let cations = Self::expanded(&formula.cations);
        let anions = Self::expanded(&formula.anions);
        let seed_role = if cations.len() <= anions.len() { IonRole::Cation } else { IonRole::Anion };
        let partner_role = seed_role.partner();
        let (seeds, partners) = if seed_role == IonRole::Cation { (&cations, &anions) } else { (&anions, &cations) };
        let growth_center = if sites.taken_in_order.is_empty() {
            sites.center
        } else {
            LatticeSites::centroid_of(&sites.taken_in_order)
        };
        let first = sites.take_nearest(seed_role, growth_center, growth_center)?;
        let mut seed_places = vec![first];

        for _ in seeds.iter().skip(1) {
            seed_places.push(sites.take_nearest(seed_role, first, growth_center)?);
        }

        let seed_centroid = LatticeSites::centroid_of(&seed_places);
        let mut partner_places = Vec::with_capacity(partners.len());

        for _ in partners {
            partner_places.push(sites.take_nearest(partner_role, seed_centroid, growth_center)?);
        }

        let seeded =
            seeds.iter().zip(seed_places).map(|(ion, position)| LatticeIon { ion: *ion, role: seed_role, position });
        let partnered = partners.iter().zip(partner_places).map(|(ion, position)| LatticeIon {
            ion: *ion,
            role: partner_role,
            position,
        });

        Some(if seed_role == IonRole::Cation {
            seeded.chain(partnered).collect()
        } else {
            partnered.chain(seeded).collect()
        })
    }

    fn sites_of(structure: CrystalStructure, step: f64, reach: i32, center: DVec3) -> (Vec<DVec3>, Vec<DVec3>) {
        let simple_cubic = structure.hole_sets().contains(&HoleSet::Cubic);
        let indices = Self::grid_indices_within(reach);
        let framework: Vec<DVec3> = indices
            .iter()
            .filter(|index| simple_cubic || Self::parity_of(**index) == 0)
            .map(|index| Self::point_at(*index, 0.0, step))
            .collect();
        let holes: Vec<DVec3> =
            structure.hole_sets().iter().flat_map(|hole_set| Self::holes_of(*hole_set, &indices, step)).collect();

        (Self::sorted_from(framework, center), Self::sorted_from(holes, center))
    }

    fn holes_of(hole_set: HoleSet, indices: &[[i32; 3]], step: f64) -> Vec<DVec3> {
        match hole_set {
            HoleSet::Octahedral => indices
                .iter()
                .filter(|index| Self::parity_of(**index) == 1)
                .map(|index| Self::point_at(*index, 0.0, step))
                .collect(),
            HoleSet::OctahedralLayers => indices
                .iter()
                .filter(|index| Self::parity_of(**index) == 1 && index[2].abs() % 2 == 0)
                .map(|index| Self::point_at(*index, 0.0, step))
                .collect(),
            HoleSet::Tetrahedral | HoleSet::Cubic => {
                indices.iter().map(|index| Self::point_at(*index, 0.5, step)).collect()
            }
            HoleSet::TetrahedralAlternate => indices
                .iter()
                .filter(|index| Self::parity_of(**index) == 0)
                .map(|index| Self::point_at(*index, 0.5, step))
                .collect(),
        }
    }

    fn step_of(structure: CrystalStructure, contact_angstrom: f64) -> f64 {
        let tetrahedral_contact = structure
            .hole_sets()
            .iter()
            .any(|hole_set| *hole_set != HoleSet::Octahedral && *hole_set != HoleSet::OctahedralLayers);

        if tetrahedral_contact { (2.0 * contact_angstrom) / 3_f64.sqrt() } else { contact_angstrom }
    }

    fn contact_angstrom_of(formula: &IonicFormula) -> f64 {
        IonCount::mean_radius(&formula.cations) + IonCount::mean_radius(&formula.anions)
    }

    fn reach_for(formula: &IonicFormula, unit_count: usize) -> i32 {
        let ions_per_role = IonCount::total_count(&formula.cations).max(IonCount::total_count(&formula.anions));

        ((Self::SITES_PER_SLOT * f64::from(ions_per_role) * unit_count as f64).cbrt() / 2.0).ceil() as i32 + 1
    }

    fn grid_indices_within(reach: i32) -> Vec<[i32; 3]> {
        let mut indices = Vec::new();

        for x in -reach..=reach {
            for y in -reach..=reach {
                for z in -reach..=reach {
                    indices.push([x, y, z]);
                }
            }
        }

        indices
    }

    fn parity_of([x, y, z]: [i32; 3]) -> i32 {
        (x + y + z).abs() % 2
    }

    fn point_at([x, y, z]: [i32; 3], shift: f64, step: f64) -> DVec3 {
        DVec3::new(f64::from(x) + shift, f64::from(y) + shift, f64::from(z) + shift) * step
    }

    fn sorted_from(mut sites: Vec<DVec3>, center: DVec3) -> Vec<DVec3> {
        let shell_of = |site: &DVec3| {
            ((site.x - center.x).abs().max((site.y - center.y).abs()).max((site.z - center.z).abs())
                * Self::DISTANCE_ROUNDING)
                .round()
        };
        let distance_of = |site: &DVec3| (site.distance(center) * Self::DISTANCE_ROUNDING).round();
        let order = |first: f64, second: f64| first.partial_cmp(&second).unwrap_or(Ordering::Equal);

        sites.sort_by(|first, second| {
            order(shell_of(first), shell_of(second))
                .then_with(|| order(first.y, second.y))
                .then_with(|| order(distance_of(first), distance_of(second)))
                .then_with(|| order(first.x, second.x))
                .then_with(|| order(first.z, second.z))
        });

        sites
    }

    fn expanded(ions: &[IonCount]) -> Vec<IonCount> {
        ions.iter().flat_map(|ion| std::iter::repeat_n(*ion, ion.count as usize)).collect()
    }
}
