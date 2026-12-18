use crate::{
    PARAM_DELIMITER, ParserError, VALUE_DELIMITER,
    generator::{Emitter, LineWriter},
    parser::{ContentLine, ContentLineParams, FromContentLine, GetTzid},
    property::VcardVersion::{self},
    types::{PartialDate, PartialDateAndOrTime, PartialDateTime, UtcOffset, Value},
};
use std::fmt::Write;

fn default_value_type_common(name: &str) -> Option<VcardValueType> {
    Some(match name {
        "NICKNAME" | "TITLE" | "ROLE" | "ORG" | "ADR" | "TEL" | "EMAIL" | "FN" | "N"
        | "CATEGORIES" | "NOTE" | "PRODID" | "VERSION" | "TZ" => VcardValueType::Text,
        "URL" => VcardValueType::Uri,
        "REV" => VcardValueType::Timestamp,
        _ => return None,
    })
}

fn default_value_type_v4(name: &str) -> Option<VcardValueType> {
    if let Some(ty) = default_value_type_common(name) {
        return Some(ty);
    }
    Some(match name {
        "KIND" | "XML" | "GENDER" => VcardValueType::Text,
        "SOURCE" | "PHOTO" | "IMPP" | "GEO" | "LOGO" | "MEMBER" | "RELATED" | "SOUND" | "UID"
        | "KEY" | "FBURL" | "CALADRURI" | "CALURI" => VcardValueType::Uri,
        "BDAY" | "ANNIVERSARY" => VcardValueType::DateAndOrTime,
        "LANG" => VcardValueType::LanguageTag,
        _ => return None,
    })
}

fn default_value_type_v3(name: &str) -> Option<VcardValueType> {
    if let Some(ty) = default_value_type_common(name) {
        return Some(ty);
    }
    Some(match name {
        "MAILER" | "LABEL" | "CLASS" | "PROFILE" | "SORT-STRING" | "UID" => VcardValueType::Text,
        "BDAY" => VcardValueType::Date,
        "PHOTO" | "LOGO" | "SOUND" | "KEY" => VcardValueType::Binary,
        "AGENT" => VcardValueType::Text,

        // GEO is a float pair, and 4.0-only properties are not valid in 3.0.
        _ => return None,
    })
}

fn default_value_type(name: &str, version: &VcardVersion) -> Option<VcardValueType> {
    match version {
        VcardVersion::Version4_0 => default_value_type_v4(name),
        VcardVersion::Version3_0 | VcardVersion::Version2_1 | VcardVersion::Version2_0 => {
            default_value_type_v3(name)
        }
    }
}

impl From<&VcardPropertyValue> for VcardValueType {
    fn from(value: &VcardPropertyValue) -> Self {
        match value {
            VcardPropertyValue::Text(_) => Self::Text,
            VcardPropertyValue::Uri(_) => Self::Uri,
            VcardPropertyValue::Date(_) => Self::Date,
            VcardPropertyValue::Time(_) => Self::Time,
            VcardPropertyValue::DateTime(_) => Self::DateTime,
            VcardPropertyValue::DateAndOrTime(_) => Self::DateAndOrTime,
            VcardPropertyValue::Timestamp(_) => Self::Timestamp,
            VcardPropertyValue::Boolean(_) => Self::Boolean,
            VcardPropertyValue::Integer(_) => Self::Integer,
            VcardPropertyValue::Float(_) => Self::Float,
            VcardPropertyValue::UtcOffset(_) => Self::UtcOffset,
            VcardPropertyValue::LanguageTag(_) => Self::LanguageTag,
            VcardPropertyValue::Binary(_) => Self::Binary,
            VcardPropertyValue::None(_) => Self::None,
            VcardPropertyValue::Other { ty, .. } => Self::Other(ty.to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcardValueType {
    Text,
    Uri,
    Date,
    Time,
    DateTime,
    DateAndOrTime,
    Timestamp,
    Boolean,
    Integer,
    Float,
    UtcOffset,
    LanguageTag,
    // From vCard 3.0
    Binary,
    None,
    Other(String),
}

impl From<&str> for VcardValueType {
    fn from(value: &str) -> Self {
        match value {
            "TEXT" => Self::Text,
            "URI" => Self::Uri,
            "DATE" => Self::Date,
            "DATE-TIME" => Self::DateTime,
            "DATE-AND-OR-TIME" => Self::DateAndOrTime,
            "TIMESTAMP" => Self::Timestamp,
            "BOOLEAN" => Self::Boolean,
            "INTEGER" => Self::Integer,
            "FLOAT" => Self::Float,
            "UTC-OFFSET" => Self::UtcOffset,
            "LANGUAGE-TAG" => Self::LanguageTag,
            "BINARY" => Self::Binary,
            other => Self::Other(other.to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VcardProperty {
    pub name: String,
    pub params: ContentLineParams,
    // todo: Ensure correct VALUE param when changing value
    pub value: VcardPropertyValue,
}

impl Emitter for VcardProperty {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        let mut w = LineWriter::new(w);
        w.write_str(&self.name)?;
        if !self.params.is_empty() {
            w.write_char(PARAM_DELIMITER)?;
            self.params.generate(&mut w)?;
        }
        w.write_char(VALUE_DELIMITER)?;
        self.value.generate(&mut w)?;
        w.write_str("\r\n")?;
        Ok(())
    }
}

impl GetTzid for VcardProperty {
    fn get_tzid(&self) -> Option<&str> {
        None
    }
}

impl FromContentLine<VcardVersion> for VcardProperty {
    fn from_content_line(
        content_line: ContentLine,
        version: Option<&VcardVersion>,
    ) -> Result<Self, ParserError> {
        Ok(Self {
            value: VcardPropertyValue::parse_content_line(
                &content_line.name,
                &content_line.params,
                content_line.value,
                version.unwrap_or(&VcardVersion::Version4_0),
            )?,
            name: content_line.name,
            params: content_line.params,
        })
    }
}

impl VcardPropertyValue {
    pub fn parse_content_line(
        name: &str,
        params: &ContentLineParams,
        value: String,
        version: &VcardVersion,
    ) -> Result<Self, ParserError> {
        let value_type = params
            .get_value_type()
            .map(VcardValueType::from)
            .or_else(|| default_value_type(name, version))
            .unwrap_or(VcardValueType::None);
        Ok(match value_type {
            VcardValueType::Text => VcardPropertyValue::Text(value),
            VcardValueType::Uri => VcardPropertyValue::Uri(value),
            VcardValueType::Date => VcardPropertyValue::Date(PartialDate::parse(&value)?),
            VcardValueType::Time => VcardPropertyValue::Time(value),
            VcardValueType::DateTime => {
                VcardPropertyValue::DateTime(PartialDateTime::parse(&value)?)
            }
            VcardValueType::DateAndOrTime => {
                VcardPropertyValue::DateAndOrTime(PartialDateAndOrTime::parse(&value)?)
            }
            VcardValueType::Timestamp => VcardPropertyValue::Timestamp(value),
            VcardValueType::Boolean => VcardPropertyValue::Boolean(value),
            VcardValueType::Integer => VcardPropertyValue::Integer(value),
            VcardValueType::Float => VcardPropertyValue::Float(value),
            VcardValueType::UtcOffset => VcardPropertyValue::UtcOffset(UtcOffset::parse(&value)?),
            VcardValueType::LanguageTag => VcardPropertyValue::LanguageTag(value),
            VcardValueType::Binary => VcardPropertyValue::Binary(value),
            VcardValueType::None => VcardPropertyValue::None(value),
            VcardValueType::Other(ty) => VcardPropertyValue::Other { ty, value },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcardPropertyValue {
    Text(String),
    Uri(String),
    Date(PartialDate),
    Time(String),
    DateTime(PartialDateTime),
    DateAndOrTime(PartialDateAndOrTime),
    Timestamp(String),
    Boolean(String),
    Integer(String),
    Float(String),
    UtcOffset(UtcOffset),
    LanguageTag(String),
    Binary(String),
    None(String),
    Other { ty: String, value: String },
}

impl Emitter for VcardPropertyValue {
    fn generate<W: Write>(&self, w: &mut W) -> std::fmt::Result {
        match self {
            Self::Text(val) => val.generate(w),
            Self::Uri(val) => val.generate(w),
            Self::Date(val) => val.generate(w),
            Self::Time(val) => val.generate(w),
            Self::DateTime(val) => val.generate(w),
            Self::DateAndOrTime(val) => val.generate(w),
            Self::Timestamp(val) => val.generate(w),
            Self::Boolean(val) => val.generate(w),
            Self::Integer(val) => val.generate(w),
            Self::Float(val) => val.generate(w),
            Self::UtcOffset(val) => val.generate(w),
            Self::LanguageTag(val) => val.generate(w),
            Self::Binary(val) => val.generate(w),
            Self::None(val) => val.generate(w),
            Self::Other { value, .. } => value.generate(w),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::{
        ContentLineParser,
        component::vcard::{VcardProperty, VcardPropertyValue},
        parser::FromContentLine,
        property::VcardVersion,
    };

    #[rstest]
    #[case("LOGO:http://www.example.com/pub/logos/abccorp.jpg", "LOGO", VcardPropertyValue::Uri("http://www.example.com/pub/logos/abccorp.jpg".to_owned()))]
    #[case("TITLE:hello", "TITLE", VcardPropertyValue::Text("hello".to_owned()))]
    #[case("SUMMARY:hello", "SUMMARY", VcardPropertyValue::None("hello".to_owned()))]
    #[case("SUMMARY;VALUE=TEXT:hello", "SUMMARY", VcardPropertyValue::Text("hello".to_owned()))]
    fn test_v4(#[case] line: &str, #[case] name: &str, #[case] value: VcardPropertyValue) {
        let content_line = ContentLineParser::from_slice(line.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let property =
            VcardProperty::from_content_line(content_line, Some(&VcardVersion::Version4_0))
                .unwrap();
        assert_eq!(&property.name, name);
        assert_eq!(property.value, value);
    }
}
