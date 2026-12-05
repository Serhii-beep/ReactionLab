use crate::LayoutUnit;

#[derive(Clone, Debug)]
pub struct PrecipitatePlan {
    pub substance_id: String,
    pub stand_ins: Vec<LayoutUnit>,
}
