use crate::{
    IcalTimeZone, IcalTimeZoneBuilder, ParserError,
    component::{Component, ComponentMut},
    generator::Emitter,
    parser::{ContentLine, NamedProperty, ParserOptions},
    property::{IcalCALSCALEProperty, IcalPRODIDProperty, IcalVERSIONProperty, IcalVersion},
};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct IcalTimeZoneObject {
    pub version: IcalVERSIONProperty,
    pub prodid: IcalPRODIDProperty,
    pub calscale: Option<IcalCALSCALEProperty>,
    pub other_properties: Vec<ContentLine>,
    pub timezone: IcalTimeZone,
}

impl Component for IcalTimeZoneObject {
    const NAME: &str = "VCALENDAR";

    type Builder = IcalTimeZoneObjectBuilder;

    fn get_tzids(&self) -> impl Iterator<Item = &str> {
        std::iter::empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct IcalTimeZoneObjectBuilder {
    pub content_lines: Vec<ContentLine>,
    pub timezone: Option<IcalTimeZoneBuilder>,
}

impl Component for IcalTimeZoneObjectBuilder {
    const NAME: &str = "VCALENDAR";

    type Builder = Self;

    fn get_tzids(&self) -> impl Iterator<Item = &str> {
        std::iter::empty()
    }
}

impl ComponentMut for IcalTimeZoneObjectBuilder {
    type Verified = IcalTimeZoneObject;
    type VersionType = IcalVersion;

    fn add_content_line(&mut self, content_line: ContentLine) -> Result<(), ParserError> {
        self.content_lines.push(content_line);
        Ok(())
    }

    fn add_sub_component<'a, T: Iterator<Item = std::borrow::Cow<'a, [u8]>>>(
        &mut self,
        name: &str,
        line_parser: &mut crate::ContentLineParser<'a, T>,
        options: &ParserOptions<IcalVersion>,
    ) -> Result<(), ParserError> {
        match name {
            IcalTimeZone::NAME if self.timezone.is_none() => {
                self.timezone = Some(IcalTimeZoneBuilder::from_parser(line_parser, options)?);
            }
            _ => return Err(ParserError::InvalidComponent(name.to_owned())),
        }
        Ok(())
    }

    fn build(
        self,
        options: &ParserOptions<IcalVersion>,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
    ) -> Result<Self::Verified, ParserError> {
        let mut version_prop: Option<IcalVERSIONProperty> = None;
        let mut calscale: Option<IcalCALSCALEProperty> = None;
        let mut prodid: Option<IcalPRODIDProperty> = None;
        let mut other_properties = Vec::new();

        for content_line in self.content_lines {
            let property_name = content_line.name.as_str();
            match property_name {
                IcalPRODIDProperty::NAME => {
                    prodid = Some(NamedProperty::parse_prop(
                        content_line,
                        &Default::default(),
                        None,
                    )?);
                }
                IcalCALSCALEProperty::NAME => {
                    calscale = Some(NamedProperty::parse_prop(
                        content_line,
                        &Default::default(),
                        None,
                    )?);
                }
                IcalVERSIONProperty::NAME => {
                    version_prop = Some(NamedProperty::parse_prop(
                        content_line,
                        &Default::default(),
                        None,
                    )?);
                }
                _ => other_properties.push(content_line),
            }
        }

        Ok(IcalTimeZoneObject {
            prodid: prodid.ok_or(ParserError::MissingProperty(IcalPRODIDProperty::NAME))?,
            calscale,
            version: version_prop.ok_or(ParserError::MissingProperty(IcalVERSIONProperty::NAME))?,
            other_properties,
            timezone: self.timezone.ok_or(ParserError::NotComplete)?.build(
                &ParserOptions {
                    version: Some(Default::default()),
                    ..options.clone()
                },
                None,
            )?,
        })
    }
}

impl Emitter for IcalTimeZoneObject {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str("BEGIN:")?;
        w.write_str(Self::NAME)?;
        w.write_str("\r\n")?;
        self.version.generate(w)?;
        self.prodid.generate(w)?;
        self.calscale.generate(w)?;
        for property in &self.other_properties {
            property.generate(w)?;
        }
        self.timezone.generate(w)?;
        w.write_str("END:")?;
        w.write_str(Self::NAME)?;
        w.write_str("\r\n")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use similar_asserts::assert_eq;

    use crate::{IcalTimeZoneObjectParser, generator::Emitter};

    const EXAMPLE_TIMEZONE: &str = r#"BEGIN:VCALENDAR
VERSION:2.0
PRODID:TEST
CALSCALE:GREGORIAN
BEGIN:VTIMEZONE
TZID:Europe/Berlin
BEGIN:STANDARD
DTSTART:19961027T030000
TZOFFSETFROM:+0200
TZOFFSETTO:+0100
RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU
TZNAME:CET
END:STANDARD
BEGIN:DAYLIGHT
DTSTART:19810329T020000
TZOFFSETFROM:+0100
TZOFFSETTO:+0200
RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU
TZNAME:CEST
END:DAYLIGHT
END:VTIMEZONE
END:VCALENDAR
"#;

    #[test]
    fn test_parse_timezone() {
        let timezone_object = IcalTimeZoneObjectParser::from_slice(EXAMPLE_TIMEZONE.as_bytes())
            .expect_one()
            .unwrap();
        assert_eq!(timezone_object.timezone.get_tzid(), "Europe/Berlin");
        assert_eq!(
            EXAMPLE_TIMEZONE.replace("\n", "\r\n"),
            timezone_object.generate_string()
        );
    }
}
