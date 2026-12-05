use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct IsoTimestamp;

impl IsoTimestamp {
    const SECONDS_PER_DAY: u64 = 86_400;
    const DAYS_PER_ERA: u64 = 146_097;
    const EPOCH_SHIFT_DAYS: u64 = 719_468;

    pub(crate) fn now() -> String {
        let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let seconds = since_epoch.as_secs();
        let (year, month, day) = Self::civil_of(seconds / Self::SECONDS_PER_DAY);
        let of_day = seconds % Self::SECONDS_PER_DAY;

        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
            of_day / 3600,
            of_day % 3600 / 60,
            of_day % 60,
            since_epoch.subsec_millis()
        )
    }

    fn civil_of(days_since_epoch: u64) -> (u64, u64, u64) {
        let shifted = days_since_epoch + Self::EPOCH_SHIFT_DAYS;
        let era = shifted / Self::DAYS_PER_ERA;
        let day_of_era = shifted - era * Self::DAYS_PER_ERA;
        let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
        let year = year_of_era + era * 400 + u64::from(month <= 2);

        (year, month, day)
    }
}
