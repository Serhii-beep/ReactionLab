use velopack::UpdateInfo;

#[derive(Clone, Debug)]
pub(crate) struct UpdateOffer {
    pub(crate) version: String,
    pub(crate) download_bytes: u64,
    pub(crate) info: Box<UpdateInfo>,
}

impl UpdateOffer {
    pub(crate) fn of(info: UpdateInfo) -> Self {
        let download_bytes = if info.BaseRelease.is_some() && !info.DeltasToTarget.is_empty() {
            info.DeltasToTarget.iter().map(|delta| delta.Size).sum()
        } else {
            info.TargetFullRelease.Size
        };

        Self { version: info.TargetFullRelease.Version.clone(), download_bytes, info: Box::new(info) }
    }
}
