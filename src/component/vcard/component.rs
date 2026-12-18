use super::VcardProperty;
use crate::component::component;
use crate::parser::{ContentLine, FromContentLine, ParserError, ParserOptions};
use crate::property::{
    VcardANNIVERSARYProperty, VcardBDAYProperty, VcardFNProperty, VcardLOGOProperty,
    VcardNProperty, VcardPHOTOProperty, VcardSOUNDProperty, VcardUIDProperty, VcardVERSIONProperty,
    VcardVersion,
};

component!(
    VcardContact,
    "VCARD",
    VcardProperty,
    VcardVersion,
    required_once: {
        version: VcardVERSIONProperty
    },
    required_many: {
        full_name: VcardFNProperty,
    },
    optional_many: {
        photo: VcardPHOTOProperty,
        logo: VcardLOGOProperty,
        sound: VcardSOUNDProperty,
    },
    optional_once: {
        uid: VcardUIDProperty,
        n: VcardNProperty,
        bday: VcardBDAYProperty,
        anniversary: VcardANNIVERSARYProperty,
    },
    components: {},
    extra_fields: {},
);

impl VcardContactBuilder {
    fn build_from_fields(
        VcardContactFields {
            version,
            full_name,
            photo,
            logo,
            sound,
            uid,
            n,
            bday,
            anniversary,
            other_properties,
        }: VcardContactFields,
        _: &ParserOptions<VcardVersion>,
    ) -> Result<VcardContact, ParserError> {
        let other_properties = other_properties
            .into_iter()
            .map(|content_line| VcardProperty::from_content_line(content_line, Some(&version.0)))
            .collect::<Result<_, _>>()?;

        Ok(VcardContact {
            version,
            full_name,
            photo,
            logo,
            sound,
            uid,
            n,
            bday,
            anniversary,
            other_properties,
        })
    }
}

impl VcardContact {
    pub fn get_uid(&self) -> Option<&str> {
        self.uid.as_ref().map(|uid| uid.0.as_str())
    }

    pub fn set_uid(&mut self, uid: Option<String>) {
        self.uid = uid.map(|uid| VcardUIDProperty(uid, Default::default()));
    }
}
