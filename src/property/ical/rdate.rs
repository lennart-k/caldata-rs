use crate::property::IcalVersion;
use crate::types::CalDateTime;
use crate::types::DateOrDateTimeOrPeriod;

super::property!(
    "RDATE",
    IcalVersion,
    IcalRDATEProperty,
    Vec<DateOrDateTimeOrPeriod>
);

super::property!("RDATE", IcalVersion, IcalTZRDATEProperty, Vec<CalDateTime>);

#[cfg(test)]
mod tests {
    use super::IcalRDATEProperty;
    use crate::{
        generator::Emitter,
        parser::NamedProperty,
        property::{ContentLine, IcalVersion},
    };
    use rstest::rstest;
    use std::collections::HashMap;

    #[rstest]
    #[case("RDATE:19970714T123000Z\r\n")]
    #[case("RDATE;TZID=America/New_York:19970714T083000\r\n")]
    #[case("RDATE;VALUE=PERIOD:19960403T020000Z/19960403T040000Z,\r\n")]
    #[case("RDATE;VALUE=PERIOD:19960404T010000Z/PT3H\r\n")]
    #[case(
        "RDATE;VALUE=DATE:19970101,19970120,19970217,19970421,19970526,19970704,1997\r\n 0901,19971014,19971128,19971129,19971225\r\n"
    )]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let mut timezones = HashMap::new();
        timezones.insert("America/New_York".to_owned(), None);
        let prop =
            IcalRDATEProperty::parse_prop(content_line, &IcalVersion::default(), Some(&timezones))
                .unwrap();
        similar_asserts::assert_eq!(
            prop.generate_string().trim().trim_end_matches(','),
            input.trim().trim_end_matches(',')
        );
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(
            content_line.generate_string().trim().trim_end_matches(','),
            input.trim().trim_end_matches(',')
        );
    }
}
