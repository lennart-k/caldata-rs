use std::collections::HashMap;

use crate::{
    ParserError,
    parser::{ContentLine, ParseProp},
    property::IcalVersion,
    types::Value,
};
use chrono::Duration;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct UtcOffset(pub(crate) Duration);

impl UtcOffset {
    pub fn parse(value: &str) -> Result<Self, ParserError> {
        let (sign, rest) = value.split_at(1);
        let sign = match sign {
            "+" => 1,
            "-" => -1,
            _ => return Err(ParserError::InvalidPropertyValue(value.to_string())),
        };

        let (hours, rest) = rest.split_at(2);
        let hours: u64 = hours
            .parse()
            .map_err(|_| ParserError::InvalidPropertyValue(value.to_string()))?;
        let (mins, rest) = rest.split_at(2);
        let mins: u64 = mins
            .parse::<u64>()
            .map_err(|_| ParserError::InvalidPropertyValue(value.to_string()))?
            + 60 * hours;
        let secs = if !rest.is_empty() {
            rest.parse::<u64>()
                .map_err(|_| ParserError::InvalidPropertyValue(value.to_string()))?
        } else {
            0
        } + mins * 60;

        Duration::new(secs as i64 * sign, 0)
            .ok_or_else(|| ParserError::InvalidPropertyValue(value.to_string()))
            .map(Self)
    }
}

impl Value for UtcOffset {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_char(if self.0 >= Duration::default() {
            '+'
        } else {
            '-'
        })?;
        let total_secs = self.0.num_seconds().unsigned_abs();
        let (hours, mins, secs) = (total_secs / 3600, (total_secs / 60) % 60, total_secs % 60);
        w.write_str(&format!("{hours:02}{mins:02}"))?;
        if secs != 0 {
            w.write_str(&format!("{secs:02}"))?;
        }
        Ok(())
    }
}

impl ParseProp<IcalVersion> for UtcOffset {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &IcalVersion,
    ) -> Result<Self, ParserError> {
        Self::parse(&prop.value)
    }
}

#[cfg(test)]
mod tests {
    use super::UtcOffset;
    use crate::{
        parser::{ContentLine, ParseProp},
        types::Value,
    };
    use chrono::Duration;

    #[rstest::rstest]
    #[case(Duration::new(12, 0).unwrap(), "+000012")]
    #[case(Duration::new(-12, 0).unwrap(), "-000012")]
    #[case(Duration::new(3661, 0).unwrap(), "+010101")]
    #[case(Duration::hours(10), "+1000")]
    #[case(Duration::hours(-10), "-1000")]
    #[case(Duration::minutes(10), "+0010")]
    #[case(Duration::minutes(-10), "-0010")]
    fn test_format_value(#[case] duration: Duration, #[case] out: &str) {
        similar_asserts::assert_eq!(out, &UtcOffset(duration).generate_string());
    }

    #[rstest::rstest]
    #[case(Duration::new(12, 0).unwrap(), "+000012")]
    #[case(Duration::new(-12, 0).unwrap(), "-000012")]
    #[case(Duration::new(3661, 0).unwrap(), "+010101")]
    #[case(Duration::hours(10), "+1000")]
    #[case(Duration::hours(10), "+100000")]
    #[case(Duration::hours(-10), "-1000")]
    #[case(Duration::hours(-10), "-100000")]
    #[case(Duration::minutes(10), "+0010")]
    #[case(Duration::minutes(-10), "-0010")]
    fn test_parse_prop_valid(#[case] duration: Duration, #[case] input: &str) {
        assert_eq!(
            UtcOffset::parse_prop(
                &ContentLine {
                    value: input.to_string(),
                    ..Default::default()
                },
                None,
                &Default::default()
            )
            .unwrap()
            .0,
            duration
        );
    }

    #[rstest::rstest]
    #[case("0010")]
    fn test_parse_prop_invalid(#[case] input: &str) {
        assert!(
            UtcOffset::parse_prop(
                &ContentLine {
                    value: input.to_string(),
                    ..Default::default()
                },
                None,
                &Default::default()
            )
            .is_err()
        );
    }
}
