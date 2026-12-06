use velopack::{UpdateInfo, VelopackAsset};

pub(crate) enum UpdateCommand {
    Check,
    Download(Box<UpdateInfo>),
    Apply(Box<VelopackAsset>),
}
