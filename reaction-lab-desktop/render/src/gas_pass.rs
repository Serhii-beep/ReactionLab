#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GasPass {
    EstimateScalars,
    AdvectScalars,
    AdvectVelocity,
    Curl,
    Forces,
    Divergence,
    Jacobi,
    Project,
    CarryCoordinatesA,
    CarryCoordinatesB,
    Lighting,
}

impl GasPass {
    pub(crate) const ALL: [Self; 11] = [
        Self::EstimateScalars,
        Self::AdvectScalars,
        Self::AdvectVelocity,
        Self::Curl,
        Self::Forces,
        Self::Divergence,
        Self::Jacobi,
        Self::Project,
        Self::CarryCoordinatesA,
        Self::CarryCoordinatesB,
        Self::Lighting,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::EstimateScalars => "gas estimate scalars",
            Self::AdvectScalars => "gas advect scalars",
            Self::AdvectVelocity => "gas advect velocity",
            Self::Curl => "gas curl",
            Self::Forces => "gas forces",
            Self::Divergence => "gas divergence",
            Self::Jacobi => "gas jacobi",
            Self::Project => "gas project",
            Self::CarryCoordinatesA => "gas carry coordinates a",
            Self::CarryCoordinatesB => "gas carry coordinates b",
            Self::Lighting => "gas lighting",
        }
    }

    pub(crate) fn source(self) -> String {
        let backtrace = include_str!("shaders/gas_backtrace.wgsl");
        let obstacles = include_str!("shaders/gas_obstacles.wgsl");
        let pressure = include_str!("shaders/gas_pressure.wgsl");
        let parts: &[&str] = match self {
            Self::EstimateScalars => &[backtrace, include_str!("shaders/gas_estimate.wgsl")],
            Self::AdvectScalars => &[backtrace, include_str!("shaders/gas_advect_scalars.wgsl")],
            Self::AdvectVelocity => &[include_str!("shaders/gas_advect_velocity.wgsl")],
            Self::Curl => &[include_str!("shaders/gas_curl.wgsl")],
            Self::Forces => &[obstacles, include_str!("shaders/gas_forces.wgsl")],
            Self::Divergence => &[include_str!("shaders/gas_divergence.wgsl")],
            Self::Jacobi => &[pressure, include_str!("shaders/gas_jacobi.wgsl")],
            Self::Project => &[pressure, obstacles, include_str!("shaders/gas_project.wgsl")],
            Self::CarryCoordinatesA | Self::CarryCoordinatesB => {
                &[backtrace, include_str!("shaders/gas_coordinates.wgsl")]
            }
            Self::Lighting => &[include_str!("shaders/gas_vapor.wgsl"), include_str!("shaders/gas_lighting.wgsl")],
        };

        [include_str!("shaders/gas_settings.wgsl"), include_str!("shaders/gas_grid.wgsl")]
            .iter()
            .chain(parts)
            .copied()
            .collect()
    }

    pub(crate) fn filterable_inputs(self) -> &'static [bool] {
        match self {
            Self::EstimateScalars | Self::CarryCoordinatesA | Self::CarryCoordinatesB => &[true, true],
            Self::AdvectScalars | Self::Forces => &[true, true, true],
            Self::AdvectVelocity | Self::Curl | Self::Divergence | Self::Lighting => &[true],
            Self::Jacobi => &[false, false],
            Self::Project => &[true, false],
        }
    }

    pub(crate) fn output_format(self) -> wgpu::TextureFormat {
        match self {
            Self::Divergence | Self::Jacobi => wgpu::TextureFormat::R32Float,
            _ => wgpu::TextureFormat::Rgba16Float,
        }
    }

    pub(crate) fn constants(self) -> &'static [(&'static str, f64)] {
        match self {
            Self::CarryCoordinatesB => &[("SECOND_FIELD", 1.0)],
            _ => &[],
        }
    }
}
