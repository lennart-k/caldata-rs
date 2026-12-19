mod version;
pub use version::*;

use crate::component::vcard::VcardValueType;
use crate::parser::property;
use crate::property::DefaultValueTypeResolver;
use crate::types::PartialDateAndOrTime;

property!("UID", "TEXT", VcardUIDProperty, String);
property!("FN", "TEXT", VcardFNProperty, String);
property!("N", "TEXT", VcardNProperty, String);
property!("NICKNAME", "TEXT", VcardNICKNAMEProperty, String);
property!(
    "BDAY",
    "DATE-AND-OR-TIME",
    VcardBDAYProperty,
    PartialDateAndOrTime
);
property!(
    "ANNIVERSARY",
    "DATE-AND-OR-TIME",
    VcardANNIVERSARYProperty,
    PartialDateAndOrTime
);
property!("PHOTO", "URI", VcardPHOTOProperty, String);
property!("LOGO", "URI", VcardLOGOProperty, String);
property!("SOUND", "URI", VcardSOUNDProperty, String);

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
