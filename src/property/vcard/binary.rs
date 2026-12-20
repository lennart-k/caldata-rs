use crate::parser::property;
use crate::property::VcardVersion;
use crate::types::BinaryOrUriData;

property!("PHOTO", VcardVersion, VcardPHOTOProperty, BinaryOrUriData);
property!("LOGO", VcardVersion, VcardLOGOProperty, BinaryOrUriData);
property!("SOUND", VcardVersion, VcardSOUNDProperty, BinaryOrUriData);
property!("KEY", VcardVersion, VcardKEYProperty, BinaryOrUriData);

macro_rules! convert_version {
    ($type:ident) => {
        impl $type {
            pub fn to_version_4(self) -> Self {
                let Self(data, params) = self;
                let (data, params) = data.into_uri(params);
                Self(data, params)
            }
            pub fn to_version_3(self) -> Self {
                let Self(data, params) = self;
                let (data, params) = data.into_binary(params);
                Self(data, params)
            }
        }
    };
}

convert_version!(VcardPHOTOProperty);
convert_version!(VcardLOGOProperty);
convert_version!(VcardSOUNDProperty);
convert_version!(VcardKEYProperty);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::{
        generator::Emitter,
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
        "PHOTO;X-ABCROP-RECTANGLE=AB;TYPE=JPEG;ENCODING=b:/9j/4R/+RXhpZg\r\n",
        "PHOTO;X-ABCROP-RECTANGLE=AB:data:image/jpeg;base64,/9j/4R/+RXhpZg\r\n"
    )]
    #[case(
        "PHOTO;X-ABCROP-RECTANGLE=AB;VALUE=uri:data:image/heic;base64,/9j/4R/+RXhpZg\r\n",
        "PHOTO;X-ABCROP-RECTANGLE=AB:data:image/heic;base64,/9j/4R/+RXhpZg\r\n"
    )]
    fn test_conversion(#[case] input3: &str, #[case] input4: &str) {
        let line3 = crate::ContentLineParser::from_slice(input3.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let line4 = crate::ContentLineParser::from_slice(input4.as_bytes())
            .next()
            .unwrap()
            .unwrap();
        let in_prop_3 =
            VcardPHOTOProperty::parse_prop(line3, &VcardVersion::Version3_0, None).unwrap();
        let in_prop_4 =
            VcardPHOTOProperty::parse_prop(line4, &VcardVersion::Version4_0, None).unwrap();
        assert_eq!(input3, in_prop_3.generate_string());
        assert_eq!(input4, in_prop_4.generate_string());
        let conv_prop_3_4 = in_prop_3.to_version_4();
        let conv_prop_4_3 = in_prop_4.to_version_3();
        assert_eq!(input3, conv_prop_4_3.generate_string());
        assert_eq!(input4, conv_prop_3_4.generate_string());
    }
}
