use crate::parser::{ContentLine, ParseProp};
use crate::property::IcalVersion;
use crate::types::{CalDateTimeError, Value};
use chrono::NaiveDate;
use chrono::format::StrftimeItems;
use std::collections::HashMap;

const LOCAL_DATE: &str = "%Y%m%d";
const LOCAL_DATE_ITEMS: StrftimeItems = StrftimeItems::new(LOCAL_DATE);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CalDate(pub NaiveDate);

impl PartialOrd for CalDate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CalDate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl ParseProp<IcalVersion> for CalDate {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &IcalVersion,
    ) -> Result<Self, crate::ParserError> {
        Ok(Self::parse(&prop.value)?)
    }
}

impl CalDate {
    pub fn parse(value: &str) -> Result<Self, CalDateTimeError> {
        if let Ok(date) = NaiveDate::parse_from_str(value, LOCAL_DATE) {
            return Ok(Self(date));
        }
        Err(CalDateTimeError::InvalidDatetimeFormat(value.to_string()))
    }
}

impl Value for CalDate {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        self.0.format_with_items(LOCAL_DATE_ITEMS).write_to(w)
    }
}

#[cfg(test)]
mod tests {
    use crate::types::CalDate;

    #[test]
    fn test_date() {
        let a = CalDate::parse("20121212").unwrap();
        let b = CalDate::parse("20121213").unwrap();
        assert!(b > a);
        assert!(b >= a);
    }
}
