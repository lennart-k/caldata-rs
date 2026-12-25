use crate::{
    parser::{ParseProp, ParserError},
    property::ContentLine,
    types::Value,
};
use std::{collections::HashMap, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum IcalVersion {
    Version1_0,
    #[default]
    Version2_0,
}

impl FromStr for IcalVersion {
    type Err = ParserError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "1.0" => Ok(Self::Version1_0),
            "2.0" => Ok(Self::Version2_0),
            _ => Err(ParserError::InvalidVersion),
        }
    }
}

impl Value for IcalVersion {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(match self {
            Self::Version1_0 => "1.0",
            Self::Version2_0 => "2.0",
        })
    }
}

impl ParseProp<IcalVersion> for IcalVersion {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &IcalVersion,
    ) -> Result<Self, ParserError> {
        Self::from_str(prop.value.as_str())
    }
}
super::property!("VERSION", IcalVersion, IcalVERSIONProperty, IcalVersion);

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::{
        generator::Emitter,
        parser::{ContentLine, NamedProperty},
    };

    use super::{IcalVERSIONProperty, IcalVersion};
    use rstest::rstest;

    #[rstest]
    #[case("VERSION:1.0\r\n")]
    #[case("VERSION:2.0\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop =
            IcalVERSIONProperty::parse_prop(content_line, &IcalVersion::Version2_0, None).unwrap();
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }

    #[test]
    fn invalid() {
        assert!(IcalVersion::from_str("3.0").is_err());
    }
}
