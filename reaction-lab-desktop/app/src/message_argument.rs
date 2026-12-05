#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MessageArgument {
    Text(String),
    Number(f64),
}

impl MessageArgument {
    pub(crate) fn shown(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Number(number) => Self::shown_number(*number),
        }
    }

    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Self::Text(text) => text.trim().parse().ok(),
            Self::Number(number) => Some(*number),
        }
    }

    pub(crate) fn shown_number(number: f64) -> String {
        if number.fract() == 0.0 && number.abs() < 1e15 { format!("{}", number as i64) } else { format!("{number}") }
    }
}

impl From<&str> for MessageArgument {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl From<String> for MessageArgument {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<usize> for MessageArgument {
    fn from(number: usize) -> Self {
        Self::Number(number as f64)
    }
}

impl From<u32> for MessageArgument {
    fn from(number: u32) -> Self {
        Self::Number(f64::from(number))
    }
}

impl From<i32> for MessageArgument {
    fn from(number: i32) -> Self {
        Self::Number(f64::from(number))
    }
}

impl From<f64> for MessageArgument {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}
