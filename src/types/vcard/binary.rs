use crate::{
    ParserError,
    generator::Emitter,
    parser::{ContentLineParams, ParseProp},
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

impl BinaryOrUriData {
    /// Try to convert into BINARY for better compatibility
    /// Since URI is also an allowed type, we can fall back to it if conversion fails
    pub fn into_binary(self, mut params: ContentLineParams) -> (Self, ContentLineParams) {
        if let Self::Uri(UriData(uri)) = self {
            if let Some(("data", remainder)) = uri.split_once(':')
                && let Some((mime_type, remainder)) = remainder.split_once(';')
                && let Some(("base64", data)) = remainder.split_once(',')
                && let Some(ty) = match mime_type {
                    "image/jpeg" => Some("JPEG".to_owned()),
                    "image/png" => Some("PNG".to_owned()),
                    "image/gif" => Some("GIF".to_owned()),
                    _ => None,
                }
            {
                params.set_param("TYPE", ty);
                params.set_param("ENCODING", "b");
                return (Self::Binary(BinaryData(data.to_owned())), params);
            }
            // Fallback if conversion fails
            params.set_param("VALUE", "uri");
            (Self::Uri(UriData(uri)), params)
        } else {
            (self, params)
        }
    }

    pub fn into_uri(self, mut params: ContentLineParams) -> (Self, ContentLineParams) {
        params.remove("ENCODING");
        params.remove("VALUE");

        if let Self::Binary(binary) = self {
            let mime_type = match params.get_param("TYPE") {
                Some("JPEG") => Some("image/jpeg".to_owned()),
                Some("PNG") => Some("image/png".to_owned()),
                Some("GIF") => Some("image/gif".to_owned()),
                _ => None,
            };
            // Only remove TYPE param if it was mapped correctly
            let mime_type = match mime_type {
                Some(mime_type) => {
                    params.remove("TYPE");
                    mime_type
                }
                None => "application/octet-stream".to_owned(),
            };
            (
                Self::Uri(UriData(format!(
                    "data:{mime_type};base64,{data}",
                    data = binary.0
                ))),
                params,
            )
        } else {
            (self, params)
        }
    }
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
