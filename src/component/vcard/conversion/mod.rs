use std::collections::BTreeMap;

use crate::{
    ParserError,
    component::vcard::VcardContact,
    parser::{ContentLine, ContentLineParams, NamedProperty, ParseProp},
    property::{
        VcardANNIVERSARYProperty, VcardKEYProperty, VcardKINDProperty, VcardLOGOProperty,
        VcardMEMBERProperty, VcardPHOTOProperty, VcardSOUNDProperty, VcardVERSIONProperty,
        VcardVersion,
    },
    types::{PartialDateAndOrTime, Value},
};

#[cfg(test)]
mod tests;

impl VcardContact {
    pub fn to_version(self, version: &VcardVersion) -> Result<Self, ParserError> {
        match (&self.version.0, version) {
            (VcardVersion::Version3_0, VcardVersion::Version3_0) => Ok(self),
            (VcardVersion::Version4_0, VcardVersion::Version4_0) => Ok(self),
            (VcardVersion::Version3_0, VcardVersion::Version4_0) => self.convert_3_to_4(),
            (VcardVersion::Version4_0, VcardVersion::Version3_0) => self.convert_4_to_3(),
            _ => Err(ParserError::InvalidVersion),
        }
    }

    pub fn convert_3_to_4(self) -> Result<Self, ParserError> {
        let Self {
            version: _,
            prodid,
            full_name,
            mut member,
            // convert PHOTO, LOGO, SOUND, KEY to URI
            // These are the only BINARY attributes in vcard 3.0
            photo,
            logo,
            sound,
            key,
            uid,
            n,
            mut bday,
            mut anniversary,
            mut kind,
            other_properties,
        } = self;

        let mut new_other_properties = vec![];
        let mut item_properties: BTreeMap<String, Vec<(String, ContentLine)>> = BTreeMap::new();

        if let Some(bday) = bday.as_mut() {
            bday.1.0.retain(|(param, _)| param != "X-APPLE-OMIT-YEAR");
        }

        for property in other_properties {
            match property.name.as_str() {
                "X-ANNIVERSARY" => {
                    let mut tmp_anniversary = VcardANNIVERSARYProperty::parse_prop(
                        property,
                        &VcardVersion::Version4_0,
                        None,
                    )?;
                    tmp_anniversary
                        .1
                        .0
                        .retain(|(param, _)| param != "X-APPLE-OMIT-YEAR");
                    anniversary = Some(tmp_anniversary);
                }
                "X-ABSHOWAS" if property.value == "COMPANY" => {
                    kind = Some(VcardKINDProperty(
                        "org".to_owned(),
                        ContentLineParams::default(),
                    ))
                }
                "X-ADDRESSBOOKSERVER-KIND" => {
                    kind = Some(VcardKINDProperty(
                        property.value.to_lowercase(),
                        ContentLineParams::default(),
                    ))
                }
                "X-ADDRESSBOOKSERVER-MEMBER" => {
                    member.push(VcardMEMBERProperty::parse_prop(
                        property,
                        &VcardVersion::Version4_0,
                        None,
                    )?);
                }
                _ if property.name.starts_with("ITEM")
                    && let Some((name, field)) = property.name.split_once('.') =>
                {
                    item_properties
                        .entry(name.to_owned())
                        .or_default()
                        .push((field.to_owned(), property));
                }
                _ => new_other_properties.push(property),
            }
        }

        for mut item_properties in item_properties.into_values() {
            let Some((_, label)) = item_properties.pop_if(|(field, _)| field == "X-ABLABEL") else {
                new_other_properties.extend(item_properties.into_iter().map(|(_, prop)| prop));
                continue;
            };
            match label.value.as_str() {
                "_$!<Anniversary>!$_"
                    if let Some((_, abdate)) =
                        item_properties.pop_if(|(field, _)| field == "X-ABDATE") =>
                {
                    anniversary = Some(VcardANNIVERSARYProperty(
                        PartialDateAndOrTime::parse_prop(&abdate, None, &VcardVersion::Version4_0)?,
                        Default::default(),
                    ));
                }
                _ => {
                    new_other_properties.extend(item_properties.into_iter().map(|(_, prop)| prop));
                    new_other_properties.push(label);
                }
            }
        }

        Ok(VcardContact {
            version: VcardVERSIONProperty(VcardVersion::Version4_0, Default::default()),
            prodid,
            full_name,
            member,
            photo: photo
                .into_iter()
                .map(VcardPHOTOProperty::to_version_4)
                .collect(),
            logo: logo
                .into_iter()
                .map(VcardLOGOProperty::to_version_4)
                .collect(),
            sound: sound
                .into_iter()
                .map(VcardSOUNDProperty::to_version_4)
                .collect(),
            key: key
                .into_iter()
                .map(VcardKEYProperty::to_version_4)
                .collect(),
            uid,
            n,
            bday,
            anniversary,
            kind,
            other_properties: new_other_properties,
        })
    }

    pub fn convert_4_to_3(self) -> Result<Self, ParserError> {
        let Self {
            version: _,
            prodid,
            full_name,
            member,
            photo,
            logo,
            sound,
            key,
            uid,
            n,
            mut bday,
            anniversary,
            kind,
            mut other_properties,
        } = self;

        if let Some(bday) = bday.as_mut()
            && let Some(date) = bday.0.date.as_mut()
        {
            if date.year.is_none() {
                date.year = Some(1604);
                bday.1
                    .0
                    .push(("X-APPLE-OMIT-YEAR".to_owned(), vec!["1604".to_owned()]));
            }
            date.month = Some(date.month.unwrap_or(1));
        }

        if let Some(mut anniversary) = anniversary
            // Try to find a free index
            // Extremely unlikely to fail so I'm fine with silently failing
            && let Some(free_item) = (1..100).into_iter().find(|num| {
                !other_properties
                    .iter()
                    .any(|line| line.name.starts_with(&format!("ITEM{num}")))
            })
        {
            if let Some(date) = anniversary.0.date.as_mut() {
                if date.year.is_none() {
                    date.year = Some(1604);
                    anniversary
                        .1
                        .0
                        .push(("X-APPLE-OMIT-YEAR".to_owned(), vec!["1604".to_owned()]));
                }
                date.month = Some(date.month.unwrap_or(1));
            }
            other_properties.push(ContentLine {
                name: format!("ITEM{free_item}.X-ABDATE"),
                params: ContentLineParams(vec![("TYPE".to_owned(), vec!["PREF".to_owned()])]),
                value: anniversary.0.generate_string(),
            });
            other_properties.push(ContentLine {
                name: format!("ITEM{free_item}.X-ABLABEL"),
                params: ContentLineParams::default(),
                value: "_$!<Anniversary>!$_".to_owned(),
            });
            let mut x_anniversary: ContentLine = anniversary.into();
            x_anniversary.name = "X-ANNIVERSARY".to_owned();
            other_properties.push(x_anniversary);
        }

        for member in member {
            let mut x_member: ContentLine = member.into();
            x_member.name = "X-ADDRESSBOOKSERVER-MEMBER".to_owned();
            other_properties.push(x_member);
        }

        if let Some(kind) = kind {
            match kind.0.as_str() {
                "org" => {
                    other_properties.push(ContentLine {
                        name: "X-ABSHOWAS".to_owned(),
                        params: ContentLineParams::default(),
                        value: "COMPANY".to_owned(),
                    });
                }
                // implicit, do nothing
                "individual" => {}
                // including "group"
                other => {
                    other_properties.push(ContentLine {
                        name: "X-ADDRESSBOOKSERVER-KIND".to_owned(),
                        params: ContentLineParams::default(),
                        value: other.to_uppercase(),
                    });
                }
            }
        }

        Ok(VcardContact {
            version: VcardVERSIONProperty(VcardVersion::Version3_0, Default::default()),
            prodid,
            full_name,
            member: Vec::new(),
            photo: photo
                .into_iter()
                .map(VcardPHOTOProperty::to_version_3)
                .collect(),
            logo: logo
                .into_iter()
                .map(VcardLOGOProperty::to_version_3)
                .collect(),
            sound: sound
                .into_iter()
                .map(VcardSOUNDProperty::to_version_3)
                .collect(),
            key: key
                .into_iter()
                .map(VcardKEYProperty::to_version_3)
                .collect(),
            uid,
            n,
            bday,
            anniversary: None,
            kind: None,
            other_properties,
        })
    }
}
