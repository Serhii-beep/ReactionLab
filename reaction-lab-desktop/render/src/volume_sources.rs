use crate::gas_box::GasBox;
use crate::gas_fields::GasFields;

pub(crate) struct VolumeSources<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) fields: &'a GasFields,
    pub(crate) gas_box: &'a GasBox,
    pub(crate) noise: &'a wgpu::TextureView,
    pub(crate) incandescence: &'a wgpu::TextureView,
    pub(crate) flow_weight: f64,
    pub(crate) visible_share: f64,
}
