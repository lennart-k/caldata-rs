use chrono::Duration;

use crate::property::IcalVersion;

super::property!("DURATION", IcalVersion, IcalDURATIONProperty, Duration);

#[cfg(test)]
mod tests {
    use super::IcalDURATIONProperty;
    use crate::{generator::Emitter, parser::NamedProperty, property::ContentLine};
    use rstest::rstest;

    #[rstest]
    // #[case("DURATION:PT1H0M0S\r\n")]
    #[case("DURATION:PT1H\r\n")]
    #[case("DURATION:PT15M\r\n")]
    fn roundtrip(#[case] input: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop =
            IcalDURATIONProperty::parse_prop(content_line, &Default::default(), None).unwrap();
        similar_asserts::assert_eq!(prop.generate_string(), input);
        let content_line: ContentLine = prop.into();
        similar_asserts::assert_eq!(content_line.generate_string(), input);
    }
}
