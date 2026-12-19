use crate::{
    parser::{ParseProp, ParserError},
    property::{ContentLine, IcalVersion},
    types::Value,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Calscale {
    Gregorian,
}

impl Value for Calscale {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str("GREGORIAN")
    }
}

impl ParseProp<IcalVersion> for Calscale {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &IcalVersion,
    ) -> Result<Self, ParserError> {
        if prop.value.eq_ignore_ascii_case("GREGORIAN") {
            Ok(Self::Gregorian)
        } else {
            Err(ParserError::InvalidCalscale)
        }
    }
}
super::property!("CALSCALE", IcalVersion, IcalCALSCALEProperty, Calscale);

#[cfg(test)]
mod tests {
    use crate::{
        generator::Emitter,
        parser::{ContentLine, NamedProperty},
        property::IcalVersion,
    };

    use super::IcalCALSCALEProperty;
    use rstest::rstest;

    #[rstest]
    #[case("CALSCALE:GREGORIAN\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop =
            IcalCALSCALEProperty::parse_prop(content_line, &IcalVersion::Version2_0, None).unwrap();
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }

    #[rstest]
    #[case("CALSCALE:JULIAN\r\n")]
    fn invalid(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        assert!(
            IcalCALSCALEProperty::parse_prop(content_line, &IcalVersion::Version2_0, None).is_err()
        );
    }
}
