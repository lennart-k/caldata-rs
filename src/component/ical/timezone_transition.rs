use chrono::{DateTime, Utc};

use crate::{
    ParserError,
    component::{Component, ComponentMut},
    generator::Emitter,
    parser::{ContentLine, NamedProperty, ParserOptions},
    property::{
        IcalDTSTARTProperty, IcalRDATEProperty, IcalRRULEProperty, IcalTZNAMEProperty,
        IcalTZOFFSETFROMProperty, IcalTZOFFSETTOProperty, IcalVersion,
    },
    types::Tz,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcalTimeZoneTransition<const DAYLIGHT: bool> {
    pub dtstart: IcalDTSTARTProperty,
    pub tzoffsetfrom: IcalTZOFFSETFROMProperty,
    pub tzoffsetto: IcalTZOFFSETTOProperty,
    pub rrule: Vec<IcalRRULEProperty>,
    pub rdate: Vec<IcalRDATEProperty>,
    pub tzname: Option<IcalTZNAMEProperty>,
    pub other_properties: Vec<ContentLine>,
}

pub type IcalTimeZoneTransitionStandard = IcalTimeZoneTransition<false>;
pub type IcalTimeZoneTransitionDaylight = IcalTimeZoneTransition<true>;

impl<const DAYLIGHT: bool> Component for IcalTimeZoneTransition<DAYLIGHT> {
    const NAME: &str = if DAYLIGHT { "DAYLIGHT" } else { "STANDARD" };
    type Builder = IcalTimeZoneTransitionBuilder<DAYLIGHT>;

    fn get_tzids(&self) -> impl Iterator<Item = &str> {
        // A time zone transition cannot refer to TZIDs
        std::iter::empty()
    }
}

impl<const DAYLIGHT: bool> IcalTimeZoneTransition<DAYLIGHT> {
    pub fn truncate(self, start: DateTime<Utc>) -> Option<Self> {
        let dtstart = self.dtstart.0.utc().with_timezone(&Tz::UTC);
        let rrule: Vec<IcalRRULEProperty> = self
            .rrule
            .into_iter()
            .filter(|prop| {
                if let Ok(rrule) = prop.0.clone().validate_inside_vtimezone(dtstart) {
                    if let Some(until) = rrule.get_until()
                        && until < &start
                    {
                        // transition has ended before our object starts
                        false
                    } else {
                        true
                    }
                } else {
                    // seems invalid so keep it to be safe
                    true
                }
            })
            .collect();

        let rdate: Vec<IcalRDATEProperty> = self
            .rdate
            .into_iter()
            .filter(|prop| {
                for rdate in &prop.0 {
                    // Transition might happen after the start of our calendar object, keep it
                    if start <= rdate.clone().start().utc() {
                        return true;
                    }
                }
                false
            })
            .collect();

        if rrule.is_empty() && rdate.is_empty() && dtstart < start {
            return None;
        }
        Some(Self {
            rrule,
            rdate,
            ..self
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct IcalTimeZoneTransitionBuilder<const DAYLIGHT: bool> {
    pub other_properties: Vec<ContentLine>,
}

pub type IcalTimeZoneTransitionStandardBuilder = IcalTimeZoneTransitionBuilder<false>;
pub type IcalTimeZoneTransitionDaylightBuilder = IcalTimeZoneTransitionBuilder<true>;

impl<const DAYLIGHT: bool> Component for IcalTimeZoneTransitionBuilder<DAYLIGHT> {
    const NAME: &str = if DAYLIGHT { "DAYLIGHT" } else { "STANDARD" };
    type Builder = IcalTimeZoneTransitionBuilder<DAYLIGHT>;

    fn get_tzids(&self) -> impl Iterator<Item = &str> {
        // A time zone transition cannot refer to TZIDs
        std::iter::empty()
    }
}

impl<const DAYLIGHT: bool> ComponentMut for IcalTimeZoneTransitionBuilder<DAYLIGHT> {
    type Verified = IcalTimeZoneTransition<DAYLIGHT>;
    type VersionType = IcalVersion;

    fn add_content_line(&mut self, content_line: ContentLine) -> Result<(), ParserError> {
        self.other_properties.push(content_line);
        Ok(())
    }

    fn build(
        self,
        options: &ParserOptions<IcalVersion>,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
    ) -> Result<Self::Verified, ParserError> {
        // Make sure that they are valid
        let mut rrule = Vec::new();
        let mut rdate = Vec::new();
        let mut dtstart = None;
        let mut tzoffsetfrom = None;
        let mut tzoffsetto = None;
        let mut tzname = None;
        let mut other_properties = Vec::new();

        let version = options.version.clone().unwrap_or_default();

        for content_line in self.other_properties {
            match content_line.name.as_str() {
                IcalRRULEProperty::NAME => {
                    rrule.push(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                IcalRDATEProperty::NAME => {
                    rdate.push(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                IcalDTSTARTProperty::NAME => {
                    dtstart = Some(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                IcalTZOFFSETFROMProperty::NAME => {
                    tzoffsetfrom = Some(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                IcalTZOFFSETTOProperty::NAME => {
                    tzoffsetto = Some(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                IcalTZNAMEProperty::NAME => {
                    tzname = Some(NamedProperty::parse_prop(content_line, &version, None)?);
                }
                _ => other_properties.push(content_line),
            };
        }
        Ok(IcalTimeZoneTransition {
            dtstart: dtstart.ok_or(ParserError::MissingProperty(IcalDTSTARTProperty::NAME))?,
            tzoffsetfrom: tzoffsetfrom
                .ok_or(ParserError::MissingProperty(IcalTZOFFSETFROMProperty::NAME))?,
            tzoffsetto: tzoffsetto
                .ok_or(ParserError::MissingProperty(IcalTZOFFSETTOProperty::NAME))?,
            rrule,
            rdate,
            tzname,
            other_properties,
        })
    }
}

impl<const DAYLIGHT: bool> Emitter for IcalTimeZoneTransition<DAYLIGHT> {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str("BEGIN:")?;
        w.write_str(Self::NAME)?;
        w.write_str("\r\n")?;
        self.dtstart.generate(w)?;
        self.tzoffsetfrom.generate(w)?;
        self.tzoffsetto.generate(w)?;
        self.rrule.generate(w)?;
        self.rdate.generate(w)?;
        self.tzname.generate(w)?;
        for property in &self.other_properties {
            property.generate(w)?;
        }
        w.write_str("END:")?;
        w.write_str(Self::NAME)?;
        w.write_str("\r\n")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use chrono::Duration;

    use crate::{
        ComponentParser, IcalTimeZoneTransitionDaylight, IcalTimeZoneTransitionStandard,
        generator::Emitter,
        types::{CalDateTime, UtcOffset},
    };

    const EXAMPLE_DAYLIGHT: &str = r#"BEGIN:DAYLIGHT
DTSTART:19760425T020000
TZOFFSETFROM:-0500
TZOFFSETTO:-0400
RRULE:FREQ=YEARLY;UNTIL=19860427T070000Z;BYMONTH=4;BYDAY=-1SU
TZNAME:ET
COMMENT:HELLO
END:DAYLIGHT
"#;

    const EXAMPLE_STANDARD: &str = r#"BEGIN:STANDARD
DTSTART:19760425T020000
TZOFFSETFROM:-0500
TZOFFSETTO:-0400
RRULE:FREQ=YEARLY;UNTIL=19860427T070000Z;BYMONTH=4;BYDAY=-1SU
TZNAME:ET
COMMENT:HELLO
END:STANDARD
"#;

    #[test]
    fn test_parse_timezone_transitions() {
        let transition = ComponentParser::<'_, IcalTimeZoneTransitionDaylight, _>::from_slice(
            EXAMPLE_DAYLIGHT.as_bytes(),
        )
        .expect_one()
        .unwrap();
        assert_eq!(
            transition.tzoffsetfrom.0,
            UtcOffset(Duration::new(-5 * 3600, 0).unwrap())
        );
        assert_eq!(
            transition.tzoffsetto.0,
            UtcOffset(Duration::new(-4 * 3600, 0).unwrap())
        );
        assert_matches!(
            transition.dtstart.0,
            crate::types::CalDateOrDateTime::DateTime(CalDateTime(_))
        );
    }

    #[test]
    fn test_generate_daylight() {
        let transition = ComponentParser::<'_, IcalTimeZoneTransitionDaylight, _>::from_slice(
            EXAMPLE_DAYLIGHT.as_bytes(),
        )
        .expect_one()
        .unwrap();
        similar_asserts::assert_eq!(
            EXAMPLE_DAYLIGHT.replace("\n", "\r\n"),
            transition.generate_string()
        );
    }

    #[test]
    fn test_generate_standard() {
        let transition = ComponentParser::<'_, IcalTimeZoneTransitionStandard, _>::from_slice(
            EXAMPLE_STANDARD.as_bytes(),
        )
        .expect_one()
        .unwrap();
        similar_asserts::assert_eq!(
            EXAMPLE_STANDARD.replace("\n", "\r\n"),
            transition.generate_string()
        );
    }
}
