use crate::{
    parser::{ParseProp, ParserError},
    property::ContentLine,
    types::Value,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum IcalVersion {
    Version1_0,
    #[default]
    Version2_0,
}

impl TryFrom<&str> for IcalVersion {
    type Error = ParserError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "1.0" => Ok(Self::Version1_0),
            "2.0" => Ok(Self::Version2_0),
            _ => Err(ParserError::InvalidVersion),
        }
    }
}

impl Value for IcalVersion {
    fn value_type(&self) -> Option<&'static str> {
        Some("TEXT")
    }

    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(match self {
            Self::Version1_0 => "1.0",
            Self::Version2_0 => "2.0",
        })
    }
}

impl ParseProp for IcalVersion {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _default_type: &str,
    ) -> Result<Self, ParserError> {
        Self::try_from(prop.value.as_str())
    }
}
super::property!("VERSION", "TEXT", IcalVERSIONProperty, IcalVersion);
