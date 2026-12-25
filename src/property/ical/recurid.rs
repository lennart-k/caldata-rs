use std::{collections::HashMap, fmt::Write};

use crate::{
    PARAM_DELIMITER, VALUE_DELIMITER,
    generator::{Emitter, LineWriter},
    parser::{ContentLine, ContentLineParams, GetTzid, NamedProperty, ParseProp, ParserError},
    property::IcalVersion,
    types::{CalDateOrDateTime, Value},
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RecurIdRange {
    #[default]
    This,
    ThisAndFuture,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcalRECURIDProperty(
    pub CalDateOrDateTime,
    pub ContentLineParams,
    pub RecurIdRange,
);
impl NamedProperty for IcalRECURIDProperty {
    const NAME: &'static str = "RECURRENCE-ID";
    type VersionType = IcalVersion;

    fn parse_prop(
        prop: ContentLine,
        version: &IcalVersion,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
    ) -> Result<Self, ParserError> {
        let dt = ParseProp::parse_prop(&prop, timezones, version)?;
        let range = match prop.params.get_param("RANGE") {
            Some("THISANDFUTURE") => RecurIdRange::ThisAndFuture,
            None => RecurIdRange::This,
            _ => return Err(ParserError::InvalidPropertyType(prop.generate_string())),
        };
        Ok(Self(dt, prop.params, range))
    }

    fn utc_or_local(self) -> Self {
        let Self(dt, mut params, range) = self;
        params.remove("TZID");
        Self(dt.utc_or_local(), params, range)
    }
}

impl GetTzid for IcalRECURIDProperty {
    fn get_tzid(&self) -> Option<&str> {
        self.1.get_tzid()
    }
}

impl Emitter for IcalRECURIDProperty {
    fn generate<W: std::fmt::Write>(&self, i: &mut W) -> std::fmt::Result {
        {
            let mut w = LineWriter::new(i);
            w.write_str(Self::NAME)?;
            if !self.1.is_empty() {
                w.write_char(PARAM_DELIMITER)?;
                self.1.generate(&mut w)?;
            }
            w.write_char(VALUE_DELIMITER)?;
            self.0.generate(&mut w)?;
        }
        i.write_str("\r\n")?;
        Ok(())
    }
}

impl IcalRECURIDProperty {
    pub fn new(val: CalDateOrDateTime, range: RecurIdRange) -> Self {
        let params = if val.is_date() {
            ContentLineParams(vec![("VALUE".to_owned(), vec!["DATE".to_owned()])])
        } else {
            ContentLineParams::default()
        };
        Self(val, params, range)
    }

    pub fn validate_dtstart(&self, dtstart: &CalDateOrDateTime) -> Result<(), ParserError> {
        match (&self.0, dtstart) {
            (CalDateOrDateTime::DateTime(recur_dt), CalDateOrDateTime::DateTime(start_dt))
                if recur_dt.timezone() != start_dt.timezone() =>
            {
                Err(ParserError::DtstartNotMatchingRecurId)
            }
            (CalDateOrDateTime::Date(_), CalDateOrDateTime::Date(_)) => Ok(()),
            _ => Err(ParserError::DtstartNotMatchingRecurId),
        }
    }
}

impl From<IcalRECURIDProperty> for crate::property::ContentLine {
    fn from(value: IcalRECURIDProperty) -> Self {
        Self {
            name: IcalRECURIDProperty::NAME.to_owned(),
            params: value.1,
            value: value.0.generate_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IcalRECURIDProperty;
    use crate::{
        generator::Emitter,
        parser::{ContentLine, NamedProperty},
        property::IcalVersion,
    };
    use rstest::rstest;

    #[rstest]
    #[case("RECURRENCE-ID;VALUE=DATE:19960401\r\n")]
    #[case("RECURRENCE-ID;RANGE=THISANDFUTURE:19960120T120000Z\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop =
            IcalRECURIDProperty::parse_prop(content_line, &IcalVersion::default(), None).unwrap();
        similar_asserts::assert_eq!(prop.generate_string(), input);
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }
}
