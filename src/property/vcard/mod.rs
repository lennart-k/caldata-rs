mod version;
pub use version::*;
mod binary;
use crate::parser::property;
pub use binary::*;

use crate::property::DefaultValueTypeResolver;
use crate::types::PartialDateAndOrTime;

property!("UID", VcardVersion, VcardUIDProperty, String);
property!("PRODID", VcardVersion, VcardPRODIDProperty, String);
property!("MEMBER", VcardVersion, VcardMEMBERProperty, String);
property!("KIND", VcardVersion, VcardKINDProperty, String);
property!("FN", VcardVersion, VcardFNProperty, String);
property!("N", VcardVersion, VcardNProperty, String);
property!("NICKNAME", VcardVersion, VcardNICKNAMEProperty, String);
property!(
    "BDAY",
    VcardVersion,
    VcardBDAYProperty,
    PartialDateAndOrTime
);
property!(
    "ANNIVERSARY",
    VcardVersion,
    VcardANNIVERSARYProperty,
    PartialDateAndOrTime
);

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
            "text" => Self::Text,
            "uri" => Self::Uri,
            "date" => Self::Date,
            "date-time" => Self::DateTime,
            "date-and-or-time" => Self::DateAndOrTime,
            "timestamp" => Self::Timestamp,
            "boolean" => Self::Boolean,
            "integer" => Self::Integer,
            "float" => Self::Float,
            "utc-offset" => Self::UtcOffset,
            "language-tag" => Self::LanguageTag,
            "binary" => Self::Binary,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl DefaultValueTypeResolver for VcardVersion {
    type ValueType = VcardValueType;

    fn resolve_default_value_type(&self, name: &str) -> Option<Self::ValueType> {
        match self {
            VcardVersion::Version4_0 => default_value_type_v4(name),
            VcardVersion::Version3_0 | VcardVersion::Version2_1 | VcardVersion::Version2_0 => {
                default_value_type_v3(name)
            }
        }
    }
}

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

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::property::{DefaultValueTypeResolver, VcardValueType, VcardVersion};

    #[rstest]
    #[case("VERSION:1.0\r\n", VcardValueType::Text)]
    #[case("FN:John Doe\r\n", VcardValueType::Text)]
    fn value_type_common(#[case] input: &str, #[case] expected: VcardValueType) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();

        assert_eq!(
            VcardVersion::Version3_0
                .resolve_value_type(&content_line)
                .unwrap(),
            expected
        );
        assert_eq!(
            VcardVersion::Version4_0
                .resolve_value_type(&content_line)
                .unwrap(),
            expected
        );
    }

    #[rstest]
    #[case(
        "VERSION:1.0\r\n",
        VcardVersion::Version3_0,
        Some(VcardValueType::Text)
    )]
    #[case(
        "LABEL:HALLO\r\n",
        VcardVersion::Version3_0,
        Some(VcardValueType::Text)
    )]
    #[case("UID:HALLO\r\n", VcardVersion::Version3_0, Some(VcardValueType::Text))]
    #[case("UID:HALLO\r\n", VcardVersion::Version4_0, Some(VcardValueType::Uri))]
    #[case(
        "UID;VALUE=text:HALLO\r\n",
        VcardVersion::Version4_0,
        Some(VcardValueType::Text)
    )]
    #[case(
        "BDAY:--0324\r\n",
        VcardVersion::Version4_0,
        Some(VcardValueType::DateAndOrTime)
    )]
    #[case(
        "BDAY;VALUE=date:--0324\r\n",
        VcardVersion::Version4_0,
        Some(VcardValueType::Date)
    )]
    #[case("LOGO:\r\n", VcardVersion::Version4_0, Some(VcardValueType::Uri))]
    #[case("PHOTO:\r\n", VcardVersion::Version4_0, Some(VcardValueType::Uri))]
    #[case("LOGO:\r\n", VcardVersion::Version3_0, Some(VcardValueType::Binary))]
    #[case("PHOTO:\r\n", VcardVersion::Version3_0, Some(VcardValueType::Binary))]
    fn value_type_specific(
        #[case] input: &str,
        #[case] version: VcardVersion,
        #[case] expected: Option<VcardValueType>,
    ) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();

        assert_eq!(version.resolve_value_type(&content_line), expected);
    }
}
