use accesskit::Role;

use crate::element_key::ElementKey;
use crate::live_region::LiveRegion;
use crate::numeric_value::NumericValue;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Access {
    pub role: Option<Role>,
    pub label: Option<String>,
    pub description: Option<String>,
    pub value: Option<String>,
    pub expanded: Option<bool>,
    pub toggled: Option<bool>,
    pub selected: Option<bool>,
    pub live: Option<LiveRegion>,
    pub hidden: bool,
    pub modal: bool,
    pub active_descendant: Option<ElementKey>,
    pub controls: Option<ElementKey>,
    pub keyboard_shortcut: Option<String>,
    pub numeric: Option<NumericValue>,
}
