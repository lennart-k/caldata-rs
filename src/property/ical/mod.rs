use crate::parser::{ContentLine, ContentLineParams, property};
use crate::property::DefaultValueTypeResolver;
use crate::types::UtcOffset;

mod calscale;
pub use calscale::*;
mod dtend;
pub use dtend::*;
mod dtstamp;
pub use dtstamp::*;
mod dtstart;
pub use dtstart::*;
mod due;
pub use due::*;
mod duration;
pub use duration::*;
mod exdate;
pub use exdate::*;
mod rdate;
pub use rdate::*;
mod recurid;
pub use recurid::*;
mod version;
pub use version::*;

property!("UID", "TEXT", IcalUIDProperty, String);
property!("SUMMARY", "TEXT", IcalSUMMARYProperty, String);
property!(
    "RRULE",
    "RECUR",
    IcalRRULEProperty,
    crate::rrule::RRule<crate::rrule::Unvalidated>
);
property!(
    "EXRULE",
    "RECUR",
    IcalEXRULEProperty,
    crate::rrule::RRule<crate::rrule::Unvalidated>
);
property!("PRODID", "TEXT", IcalPRODIDProperty, String);

property!("METHOD", "TEXT", IcalMETHODProperty, String);

property!("TZID", "TEXT", IcalTZIDProperty, String);
property!("X-LIC-LOCATION", "TEXT", IcalXLICLOCATIONProperty, String);
property!("TZNAME", "TEXT", IcalTZNAMEProperty, String);

property!(
    "TZOFFSETFROM",
    "UTC-OFFSET",
    IcalTZOFFSETFROMProperty,
    UtcOffset
);
property!(
    "TZOFFSETTO",
    "UTC-OFFSET",
    IcalTZOFFSETTOProperty,
    UtcOffset
);

pub enum IcalValueType {
    Binary,
    Boolean,
    CalAddress,
    Date,
    DateTime,
    Duration,
    Float,
    Integer,
    Period,
    Recur,
    Text,
    Time,
    Uri,
    UtcOffset,
    Other(String),
    None,
}

impl From<&str> for IcalValueType {
    fn from(value: &str) -> Self {
        match value {
            "BINARY" => Self::Binary,
            "BOOLEAN" => Self::Boolean,
            "CAL-ADRESS" => Self::CalAddress,
            "DATE" => Self::Date,
            "DATE-TIME" => Self::DateTime,
            "DURATION" => Self::Duration,
            "FLOAT" => Self::Float,
            "INTEGER" => Self::Integer,
            "PERIOD" => Self::Period,
            "RECUR" => Self::Recur,
            "TEXT" => Self::Text,
            "TIME" => Self::Time,
            "URI" => Self::Uri,
            "UTC-OFFSET" => Self::UtcOffset,
            other => Self::Other(other.to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcalProperty {
    pub name: String,
    pub params: ContentLineParams,
    // Here, we cannot parse the value yet since the VALUE parameter doesn't yield a well-defined type
    // Example: GEO is of type FLOAT but actually a tuple of two floats
    pub value: String,
}

pub trait GetIcalValueType {
    fn get_ical_value_type(&self, version: &IcalVersion) -> IcalValueType;
}

impl GetIcalValueType for ContentLine {
    fn get_ical_value_type(&self, version: &IcalVersion) -> IcalValueType {
        self.params
            .get_value_type()
            .map(IcalValueType::from)
            .or_else(|| version.resolve_default_value_type(&self.name))
            .unwrap_or(IcalValueType::None)
    }
}

impl DefaultValueTypeResolver for IcalVersion {
    type ValueType = IcalValueType;

    fn resolve_default_value_type(&self, name: &str) -> Option<Self::ValueType> {
        default_ical_value_type_v2(name)
    }
}

// RFC 5545
fn default_ical_value_type_v2(name: &str) -> Option<IcalValueType> {
    Some(match name {
        // calendar props
        "CALSCALE" => IcalValueType::Text,
        "METHOD" => IcalValueType::Text,
        "PRODID" => IcalValueType::Text,
        // component
        "ATTACH" => IcalValueType::Uri,
        "CATEGORIES" | "CLASS" | "COMMENT" | "DESCRIPTION" => IcalValueType::Text,
        "GEO" => IcalValueType::Float,
        "LOCATION" | "RESOURCES" | "STATUS" | "SUMMARY" | "TRANSP" => IcalValueType::Text,
        "PERCENT-COMPLETE" | "PRIORITY" => IcalValueType::Integer,
        "COMPLETED" | "DTEND" | "DUE" | "DTSTART" => IcalValueType::DateTime,
        "DURATION" => IcalValueType::Duration,
        "FREEBUSY" => IcalValueType::Period,
        // TIMEZONE
        "TZID" | "TZNAME" => IcalValueType::Text,
        "TZOFFSETFROM" | "TZOFFSETTO" => IcalValueType::UtcOffset,
        "TZURL" => IcalValueType::Uri,
        // relationship properties
        "ATTENDEE" | "ORGANIZER" => IcalValueType::CalAddress,
        "CONTACT" => IcalValueType::Text,
        "RECURRENCE-ID" => IcalValueType::DateTime,
        "RELATED-TO" => IcalValueType::Text,
        "URL" => IcalValueType::Uri,
        "UID" => IcalValueType::Text,
        // recurrence
        "EXDATE" | "RDATE" => IcalValueType::DateTime,
        // EXRULE is not actually part of RFC 5545
        "RRULE" | "EXRULE" => IcalValueType::Recur,
        // alarm
        "ACTION" => IcalValueType::Text,
        "REPEAT" => IcalValueType::Integer,
        "TRIGGER" => IcalValueType::Duration,
        // change management
        "CREATED" | "DTSTAMP" | "LAST-MODIFIED" => IcalValueType::DateTime,
        "SEQUENCE" => IcalValueType::Integer,
        // misselaneous
        "REQUEST-STATUS" => IcalValueType::Text,
        _ => return None,
    })
}
