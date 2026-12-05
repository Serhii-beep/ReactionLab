use crate::chart_emphasis::ChartEmphasis;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChartSeries {
    pub(crate) values: Vec<Option<f64>>,
    pub(crate) emphasis: ChartEmphasis,
}
