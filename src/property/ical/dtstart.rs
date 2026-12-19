use crate::{parser::ContentLineParams, property::IcalVersion, types::CalDateOrDateTime};

super::property!(
    "DTSTART",
    IcalVersion,
    IcalDTSTARTProperty,
    CalDateOrDateTime
);

impl IcalDTSTARTProperty {
    pub fn new(val: CalDateOrDateTime) -> Self {
        let params = if val.is_date() {
            ContentLineParams(vec![("VALUE".to_owned(), vec!["DATE".to_owned()])])
        } else {
            ContentLineParams::default()
        };
        Self(val, params)
    }
}

#[cfg(test)]
mod tests {
    use super::IcalDTSTARTProperty;
    use crate::{generator::Emitter, parser::NamedProperty, property::ContentLine};
    use rstest::rstest;
    use std::collections::HashMap;

    #[rstest]
    #[case("DTSTART:19980118T073000Z\r\n")]
    #[case("DTSTART;TZID=Europe/Berlin:19980118T073000Z\r\n")]
    #[case("DTSTART;TZID=W. Europe Standard Time:20210527T120000\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let mut timezones = HashMap::new();
        timezones.insert("Europe/Berlin".to_owned(), Some(chrono_tz::Europe::Berlin));
        timezones.insert("W. Europe Standard Time".to_owned(), None);
        let prop =
            IcalDTSTARTProperty::parse_prop(content_line, &Default::default(), Some(&timezones))
                .unwrap();
        similar_asserts::assert_eq!(prop.generate_string(), input);
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }
}
