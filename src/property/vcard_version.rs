use crate::{
    parser::{ParseProp, ParserError},
    property::ContentLine,
    types::Value,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcardVersion {
    Version2_0,
    Version2_1,
    Version3_0,
    Version4_0,
}

impl Value for VcardVersion {
    fn value_type(&self) -> Option<&'static str> {
        Some("TEXT")
    }

    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(match self {
            Self::Version2_0 => "2.0",
            Self::Version2_1 => "2.1",
            Self::Version3_0 => "3.0",
            Self::Version4_0 => "4.0",
        })
    }
}

impl ParseProp for VcardVersion {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _default_type: &str,
    ) -> Result<Self, ParserError> {
        match prop.value.to_uppercase().as_str() {
            "2.0" => Ok(Self::Version2_0),
            "2.1" => Ok(Self::Version2_1),
            "3.0" => Ok(Self::Version3_0),
            "4.0" => Ok(Self::Version4_0),
            _ => Err(ParserError::InvalidVersion),
        }
    }
}
super::property!("VERSION", "TEXT", VcardVERSIONProperty, VcardVersion);
