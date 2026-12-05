#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EngineOperation {
    Predict,
    DescribeConditions,
    DescribeSketch,
    StructureKey,
}
