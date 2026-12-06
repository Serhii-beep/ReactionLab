use crate::update_offer::UpdateOffer;

#[derive(Clone, Debug)]
pub(crate) enum UpdateState {
    Idle,
    Current,
    CheckFailed,
    Available(UpdateOffer),
    Downloading { offer: UpdateOffer, received_bytes: u64 },
    DownloadFailed(UpdateOffer),
    Ready(UpdateOffer),
    Restarting(UpdateOffer),
}
