use crate::{
    ParserError,
    generator::Emitter,
    parser::ParseProp,
    property::{DefaultValueTypeResolver, VcardValueType, VcardVersion},
    types::Value,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryData(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UriData(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryOrUriData {
    Binary(BinaryData),
    Uri(UriData),
}

impl ParseProp<VcardVersion> for BinaryOrUriData {
    fn parse_prop(
        prop: &crate::parser::ContentLine,
        _timezones: Option<&std::collections::HashMap<String, Option<chrono_tz::Tz>>>,
        version: &VcardVersion,
    ) -> Result<Self, ParserError> {
        match version.resolve_value_type(prop) {
            Some(VcardValueType::Uri) => Ok(Self::Uri(UriData::parse(&prop.value)?)),
            Some(VcardValueType::Binary) => Ok(Self::Binary(BinaryData::parse(&prop.value)?)),
            _ => Err(ParserError::InvalidPropertyType(prop.generate_string())),
        }
    }
}

impl Value for BinaryOrUriData {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        match self {
            Self::Uri(inner) => inner.generate(w),
            Self::Binary(inner) => inner.generate(w),
        }
    }
}

impl BinaryData {
    pub fn parse(value: &str) -> Result<Self, ParserError> {
        Ok(Self(value.to_owned()))
    }
}

impl UriData {
    pub fn parse(value: &str) -> Result<Self, ParserError> {
        Ok(Self(value.to_owned()))
    }
}

impl Value for BinaryData {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(&self.0)
    }
}

impl Value for UriData {
    fn generate<W: std::fmt::Write>(&self, w: &mut W) -> std::fmt::Result {
        w.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::types::{UriData, Value};

    #[rstest]
    #[case("http://www.example.com/keys/jdoe.cer")]
    #[case("data:application/pgp-keys;base64,MIICajCCAdOgAwIBAgICBE")]
    #[case("CID:JOHNQPUBLIC.part8.19960229T080000.xyzMail@example.com")]
    #[case("data:audio/basic;base64,MIICajCCAdOgAwIBAgICBEUwDQYJKoZIh")]
    #[case("http://www.example.com/pub/logos/abccorp.jpg")]
    #[case("data:image/jpeg;base64,MIICajCCAdOgAwIBAgICBEUwDQYJKoZIhvc")]
    fn test_parse_uri(#[case] input: &str) {
        let parsed = UriData::parse(input).unwrap();
        assert!(!parsed.generate_string().ends_with('-'));
        let roundtrip = UriData::parse(&parsed.generate_string()).unwrap();

        assert_eq!(parsed, roundtrip);
        assert_eq!(parsed.generate_string(), input);
    }
}
