#[derive(Clone, Debug, PartialEq)]
pub struct ParticlePlan {
    pub substance_ids: Vec<String>,
    pub seed_symbol: Option<String>,
    pub albedo: [f64; 3],
    pub loading: f64,
}
