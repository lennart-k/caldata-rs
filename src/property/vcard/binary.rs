use crate::parser::property;
use crate::property::VcardVersion;
use crate::types::BinaryOrUriData;

property!("PHOTO", VcardVersion, VcardPHOTOProperty, BinaryOrUriData);
property!("LOGO", VcardVersion, VcardLOGOProperty, BinaryOrUriData);
property!("SOUND", VcardVersion, VcardSOUNDProperty, BinaryOrUriData);
property!("KEY", VcardVersion, VcardKEYProperty, BinaryOrUriData);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::{
        parser::NamedProperty,
        property::{VcardPHOTOProperty, VcardVersion},
        types::BinaryOrUriData,
    };

    #[rstest]
    #[case(
        "PHOTO;VALUE=uri:http://www.abc.com/pub/photos/jqpublic.gif",
        VcardVersion::Version3_0,
        false
    )]
    #[case(
        "PHOTO;ENCODING=b;TYPE=JPEG:MIICajCCAdOgAwIBAgICBEUwDQYJKoZIhvcN",
        VcardVersion::Version3_0,
        true
    )]
    #[case(
        "PHOTO:http://www.example.com/pub/photos/jqpublic.gif",
        VcardVersion::Version4_0,
        false
    )]
    #[case(
        "PHOTO:data:image/jpeg;base64,MIICajCCAdOgAwIBAgICBEUwDQYJKoZIhv",
        VcardVersion::Version4_0,
        false
    )]
    fn photo(#[case] input: &str, #[case] version: VcardVersion, #[case] is_binary: bool) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop = VcardPHOTOProperty::parse_prop(content_line, &version, None).unwrap();
        assert_eq!(is_binary, matches!(prop.0, BinaryOrUriData::Binary(_)));
    }

    #[rstest]
    #[case(
        "PHOTO;ENCODING=b;TYPE=JPEG:MIICajCCAdOgAwIBAgICBEUwDQYJKoZIhvcN",
        "PHOTO;ENCODING=b;TYPE=JPEG:MIICajCCAdOgAwIBAgICBEUwDQYJKoZIhvcN"
    )]
    fn photo_convert_3_4(#[case] input: &str, #[case] output: &str) {
        let content_line = crate::ContentLineParser::from_slice(input.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let prop_3 =
            VcardPHOTOProperty::parse_prop(content_line, &VcardVersion::Version3_0, None).unwrap();
        // assert_eq!(content_line)
    }
}
