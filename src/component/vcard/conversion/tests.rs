use crate::{VcardParser, generator::Emitter, property::VcardVersion};

#[test]
fn vcard_3_convert_to_3() {
    let vcf3 = include_str!("./resources/vcard3_apple_anniversary.vcf");
    let reader = VcardParser::from_slice(vcf3.as_bytes());
    let card = reader.expect_one().unwrap();
    assert_eq!(
        card,
        card.clone().to_version(&VcardVersion::Version3_0).unwrap()
    );
}

#[test]
fn vcard_4_convert_to_4() {
    let vcf4 = include_str!("./resources/vcard4_apple_anniversary.vcf");
    let reader = VcardParser::from_slice(vcf4.as_bytes());
    let card = reader.expect_one().unwrap();
    assert_eq!(
        card,
        card.clone().to_version(&VcardVersion::Version4_0).unwrap()
    );
}

#[test]
fn vcard_3_convert_to_4() {
    let vcf3 = include_str!("./resources/vcard3_apple_anniversary.vcf");
    let vcf4 = include_str!("./resources/vcard4_apple_anniversary.vcf");
    let reader = VcardParser::from_slice(vcf3.as_bytes());
    let card = reader.expect_one().unwrap();
    assert_eq!(card.version.0, VcardVersion::Version3_0);
    similar_asserts::assert_eq!(
        vcf4,
        card.to_version(&VcardVersion::Version4_0)
            .unwrap()
            .generate_string()
            .replace("\r\n", "\n")
    );
}

#[test]
fn vcard_4_convert_to_3() {
    let vcf3 = include_str!("./resources/vcard3_apple_anniversary.vcf");
    let vcf4 = include_str!("./resources/vcard4_apple_anniversary.vcf");
    let reader = VcardParser::from_slice(vcf4.as_bytes());
    let card = reader.expect_one().unwrap();
    assert_eq!(card.version.0, VcardVersion::Version4_0);
    similar_asserts::assert_eq!(
        vcf3,
        card.to_version(&VcardVersion::Version3_0)
            .unwrap()
            .generate_string()
            .replace("\r\n", "\n")
    );
}
