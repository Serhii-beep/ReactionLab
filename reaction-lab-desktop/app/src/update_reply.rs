use crate::update_offer::UpdateOffer;

pub(crate) enum UpdateReply {
    Checked(Result<Option<UpdateOffer>, String>),
    Received(u64),
    Downloaded(Result<(), String>),
    Applying(Result<(), String>),
}
