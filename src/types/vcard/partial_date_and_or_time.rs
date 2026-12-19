use std::collections::HashMap;

use crate::{
    ParserError,
    parser::ParseProp,
    property::VcardVersion,
    types::{PartialDate, PartialTime, Value},
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartialDateAndOrTime {
    pub date: Option<PartialDate>,
    pub time: Option<PartialTime>,
}

impl PartialDateAndOrTime {
    pub fn parse(value: &str) -> Result<Self, ParserError> {
        let Some((date, time)) = value.split_once('T') else {
            return Ok(Self {
                date: Some(PartialDate::parse(value)?),
                time: None,
            });
        };
        let date = if !date.is_empty() {
            Some(PartialDate::parse(date)?)
        } else {
            None
        };
        let time = if !time.is_empty() {
            Some(PartialTime::parse(time)?)
        } else {
            None
        };
        Ok(Self { date, time })
    }
}

impl ParseProp<VcardVersion> for PartialDateAndOrTime {
    fn parse_prop(
        prop: &crate::parser::ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &VcardVersion,
    ) -> Result<Self, ParserError> {
        Self::parse(&prop.value)
    }
}
impl Value for PartialDateAndOrTime {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        if let Some(date) = &self.date {
            date.generate(w)?;
        }
        if let Some(time) = &self.time {
            w.write_char('T')?;
            time.generate(w)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::types::{PartialDate, PartialDateAndOrTime, PartialTime, Value};
    use rstest::rstest;

    #[rstest]
    // DATE-AND-OR-TIME
    #[case("19850412", PartialDateAndOrTime {date: Some(PartialDate {year: Some(1985), month: Some(4), day: Some(12)}),time: None})]
    #[case("1985-04", PartialDateAndOrTime {date: Some(PartialDate {year: Some(1985), month: Some(4), ..Default::default()}), time: None})]
    #[case("1985", PartialDateAndOrTime {date: Some(PartialDate {year: Some(1985), ..Default::default()}), time: None})]
    #[case("--0412", PartialDateAndOrTime {date: Some(PartialDate {month: Some(4), day: Some(12), ..Default::default()}), time: None})]
    #[case("---12", PartialDateAndOrTime {date: Some(PartialDate {day: Some(12), ..Default::default()}), time: None})]
    #[case("---12T102200", PartialDateAndOrTime {date: Some(PartialDate {day: Some(12), ..Default::default()}), time: Some(PartialTime {hour: Some(10), minute: Some(22), second: Some(0), ..Default::default()})})]
    #[case("T102200", PartialDateAndOrTime {time: Some(PartialTime {hour: Some(10), minute: Some(22), second: Some(0), ..Default::default()}), date: None})]
    #[case("T1022", PartialDateAndOrTime {time: Some(PartialTime {hour: Some(10), minute: Some(22), ..Default::default()}), date: None})]
    #[case("T10", PartialDateAndOrTime {time: Some(PartialTime {hour: Some(10), ..Default::default()}), date: None})]
    #[case("T-2200", PartialDateAndOrTime {time: Some(PartialTime {minute: Some(22), second: Some(0), ..Default::default()}), date: None})]
    #[case("T--00", PartialDateAndOrTime {time: Some(PartialTime {second: Some(0), ..Default::default()}), date: None})]
    #[case("T102200Z", PartialDateAndOrTime {time: Some(PartialTime {hour: Some(10), minute: Some(22), second: Some(0), offset_hour: Some(0), offset_minute: Some(0)}), date: None})]
    #[case("T102200-0800", PartialDateAndOrTime {time: Some(PartialTime {hour: Some(10), minute: Some(22), second: Some(0), offset_hour: Some(-8), offset_minute: Some(0)}), date: None})]
    fn test_parse_date_and_or_time(#[case] input: &str, #[case] value: PartialDateAndOrTime) {
        let parsed = PartialDateAndOrTime::parse(input).unwrap();
        assert_eq!(parsed, value);
        let serialized = parsed.generate_string();
        assert!(!parsed.generate_string().ends_with("T"));
        let roundtrip = PartialDateAndOrTime::parse(&serialized).unwrap();
        assert_eq!(parsed, value);
        assert_eq!(roundtrip, value);
    }
}
