use std::{collections::HashMap, ops::Sub};

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveTime, Utc};
use derive_more::From;

use crate::{
    generator::Emitter,
    parser::{ContentLine, ParseProp, ParserError},
    property::{DefaultValueTypeResolver, IcalValueType, IcalVersion},
    types::{CalDate, CalDateTime, Tz, Value},
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, From)]
pub enum CalDateOrDateTime {
    DateTime(CalDateTime),
    Date(CalDate),
}

impl From<DateTime<Tz>> for CalDateOrDateTime {
    fn from(value: DateTime<Tz>) -> Self {
        Self::DateTime(value.into())
    }
}

impl From<DateTime<Local>> for CalDateOrDateTime {
    fn from(value: DateTime<Local>) -> Self {
        Self::DateTime(value.into())
    }
}

impl From<DateTime<Utc>> for CalDateOrDateTime {
    fn from(value: DateTime<Utc>) -> Self {
        Self::DateTime(value.into())
    }
}

impl ParseProp<IcalVersion> for CalDateOrDateTime {
    fn parse_prop(
        prop: &ContentLine,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        version: &IcalVersion,
    ) -> Result<Self, ParserError> {
        Ok(match version.resolve_value_type(prop) {
            Some(IcalValueType::Date) => Self::Date(CalDate::parse_prop(prop, timezones, version)?),
            Some(IcalValueType::DateTime) => {
                Self::DateTime(CalDateTime::parse_prop(prop, timezones, version)?)
            }
            _ => {
                return Err(ParserError::InvalidPropertyType(prop.generate_string()));
            }
        })
    }
}

impl CalDateOrDateTime {
    pub fn is_date(&self) -> bool {
        matches!(self, Self::Date(_))
    }

    pub fn date_floor(&self) -> NaiveDate {
        match self {
            Self::DateTime(datetime) => datetime.date_floor(),
            Self::Date(date) => date.0,
        }
    }

    pub fn date_ceil(&self) -> NaiveDate {
        match self {
            Self::DateTime(datetime) => datetime.date_ceil(),
            Self::Date(date) => date.0,
        }
    }

    pub fn utc(&self) -> DateTime<Utc> {
        match self {
            Self::DateTime(datetime) => datetime.utc(),
            Self::Date(date) => date.0.and_time(NaiveTime::default()).and_utc(),
        }
    }

    pub fn value_type(&self) -> &'static str {
        match self {
            Self::DateTime(_) => "DATE-TIME",
            Self::Date(_) => "DATE",
        }
    }

    #[must_use]
    pub fn as_datetime_ceil(self) -> DateTime<Tz> {
        match self {
            Self::DateTime(dt) => dt.0,
            Self::Date(CalDate(date)) => date
                // Get start of next day
                .succ_opt()
                .unwrap_or(date)
                .and_time(NaiveTime::default())
                .and_local_timezone(Tz::Local)
                .earliest()
                .expect("Midnight should always exist"),
        }
    }

    #[must_use]
    pub fn as_datetime_floor(self) -> DateTime<Tz> {
        match self {
            Self::DateTime(dt) => dt.0,
            Self::Date(date) => date
                .0
                .and_time(NaiveTime::default())
                .and_local_timezone(Tz::Local)
                .earliest()
                .expect("Midnight should always exist"),
        }
    }
}

impl Sub<&CalDateOrDateTime> for CalDateOrDateTime {
    type Output = Duration;

    fn sub(self, rhs: &CalDateOrDateTime) -> Self::Output {
        self.utc() - rhs.utc()
    }
}

impl Value for CalDateOrDateTime {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        match self {
            CalDateOrDateTime::DateTime(datetime) => datetime.generate(w),
            CalDateOrDateTime::Date(date) => date.generate(w),
        }
    }

    fn utc_or_local(self) -> Self {
        match self {
            Self::DateTime(datetime) => Self::DateTime(datetime.utc_or_local()),
            Self::Date(date) => Self::Date(date.utc_or_local()),
        }
    }
}
