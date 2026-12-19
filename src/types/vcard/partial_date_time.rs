use std::collections::HashMap;

use crate::{
    ParserError,
    parser::ParseProp,
    property::VcardVersion,
    types::{PartialDate, PartialTime, Value},
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartialDateTime {
    pub date: PartialDate,
    pub time: PartialTime,
}

impl PartialDateTime {
    pub fn parse(value: &str) -> Result<Self, ParserError> {
        let (date, time) = value.split_once('T').unwrap();
        let date = PartialDate::parse(date)?;
        let time = PartialTime::parse(time)?;
        Ok(Self { date, time })
    }
}

impl Value for PartialDateTime {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        self.date.generate(w)?;
        w.write_char('T')?;
        self.time.generate(w)?;
        Ok(())
    }
}

impl ParseProp<VcardVersion> for PartialDateTime {
    fn parse_prop(
        prop: &crate::parser::ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &VcardVersion,
    ) -> Result<Self, ParserError> {
        Self::parse(&prop.value)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::types::{PartialDate, PartialDateTime, PartialTime, Value};

    #[rstest]
    // DATE-TIME
    #[case("19961022T140000", PartialDateTime {date: PartialDate {year: Some(1996), month: Some(10), day: Some(22)}, time: PartialTime {hour: Some(14), minute: Some(0), second: Some(0), ..Default::default()}})]
    #[case("--1022T1400", PartialDateTime {date: PartialDate {month: Some(10), day: Some(22), ..Default::default()}, time: PartialTime {hour: Some(14), minute: Some(0), ..Default::default()}})]
    #[case("---22T14", PartialDateTime {date: PartialDate {day: Some(22), ..Default::default()}, time: PartialTime {hour: Some(14), ..Default::default()}})]
    fn test_parse_datetime(#[case] input: &str, #[case] value: PartialDateTime) {
        let parsed = PartialDateTime::parse(input).unwrap();
        assert_eq!(parsed, value);
        let serialized = parsed.generate_string();
        assert!(!parsed.generate_string().ends_with("T"));
        let roundtrip = PartialDateTime::parse(&serialized).unwrap();
        assert_eq!(parsed, value);
        assert_eq!(roundtrip, value);
    }
}
