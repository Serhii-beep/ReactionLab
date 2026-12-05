use reaction_lab_render::glam::DVec3;

use crate::ion_role::IonRole;

pub(crate) struct LatticeSites {
    pub(crate) cation_sites: Vec<DVec3>,
    pub(crate) anion_sites: Vec<DVec3>,
    pub(crate) cation_taken: Vec<bool>,
    pub(crate) anion_taken: Vec<bool>,
    pub(crate) taken_in_order: Vec<DVec3>,
    pub(crate) center: DVec3,
}

impl LatticeSites {
    const TIE_SHARE: f64 = 1e-3;

    pub(crate) fn take_nearest(&mut self, role: IonRole, target: DVec3, tie_target: DVec3) -> Option<DVec3> {
        let (sites, taken) = match role {
            IonRole::Cation => (&self.cation_sites, &mut self.cation_taken),
            IonRole::Anion => (&self.anion_sites, &mut self.anion_taken),
        };
        let mut nearest: Option<usize> = None;
        let mut nearest_score = f64::INFINITY;

        for (index, site) in sites.iter().enumerate() {
            let score = if taken[index] {
                f64::INFINITY
            } else {
                site.distance(target) + Self::TIE_SHARE * site.distance(tie_target)
            };

            if score < nearest_score {
                nearest = Some(index);
                nearest_score = score;
            }
        }

        let index = nearest?;

        taken[index] = true;
        self.taken_in_order.push(sites[index]);

        Some(sites[index])
    }

    pub(crate) fn centroid_of(points: &[DVec3]) -> DVec3 {
        let sum = points.iter().fold(DVec3::ZERO, |sum, point| sum + *point);

        sum * (1.0 / points.len().max(1) as f64)
    }
}
