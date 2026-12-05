use crate::chart_series::ChartSeries;
use crate::chart_tick::ChartTick;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TemperatureChart {
    pub(crate) kelvins: Vec<f64>,
    pub(crate) series: Vec<ChartSeries>,
    pub(crate) minimum: f64,
    pub(crate) maximum: f64,
    pub(crate) ticks: Vec<ChartTick>,
    pub(crate) marker_kelvin: f64,
    pub(crate) marker_value: Option<f64>,
    pub(crate) label: String,
}
