use crate::{
    parser::{ParseProp, ParserError, property},
    property::ContentLine,
    types::Value,
};
use std::{collections::HashMap, str::FromStr};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum VcardVersion {
    Version2_0,
    Version2_1,
    Version3_0,
    Version4_0,
}

impl FromStr for VcardVersion {
    type Err = ParserError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "2.0" => Ok(Self::Version2_0),
            "2.1" => Ok(Self::Version2_1),
            "3.0" => Ok(Self::Version3_0),
            "4.0" => Ok(Self::Version4_0),
            _ => Err(ParserError::InvalidVersion),
        }
    }
}

impl Value for VcardVersion {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(match self {
            Self::Version2_0 => "2.0",
            Self::Version2_1 => "2.1",
            Self::Version3_0 => "3.0",
            Self::Version4_0 => "4.0",
        })
    }
}

impl ParseProp<VcardVersion> for VcardVersion {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &VcardVersion,
    ) -> Result<Self, ParserError> {
        Self::from_str(prop.value.as_str())
    }
}
property!("VERSION", VcardVersion, VcardVERSIONProperty, VcardVersion);

#[cfg(test)]
mod tests {
    use super::{VcardVERSIONProperty, VcardVersion};
    use crate::{
        generator::Emitter,
        parser::{ContentLine, NamedProperty},
    };
    use rstest::rstest;
    use std::str::FromStr;

    #[rstest]
    #[case("VERSION:2.0\r\n")]
    #[case("VERSION:2.1\r\n")]
    #[case("VERSION:3.0\r\n")]
    #[case("VERSION:4.0\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop = VcardVERSIONProperty::parse_prop(content_line, &VcardVersion::Version3_0, None)
            .unwrap();
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }

    #[test]
    fn invalid() {
        assert!(VcardVersion::from_str("5.0").is_err());
    }
}
