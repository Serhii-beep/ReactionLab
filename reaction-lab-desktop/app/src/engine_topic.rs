#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EngineTopic {
    Verdicts { generation: u64 },
    Focus { generation: u64 },
    Prediction { generation: u64 },
    SketchDescription { generation: u64 },
    SketchKey { generation: u64 },
}
