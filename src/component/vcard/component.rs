use crate::component::component;
use crate::parser::{ContentLine, ParserError, ParserOptions};
use crate::property::{
    VcardANNIVERSARYProperty, VcardBDAYProperty, VcardFNProperty, VcardKEYProperty,
    VcardKINDProperty, VcardLOGOProperty, VcardMEMBERProperty, VcardNProperty, VcardPHOTOProperty,
    VcardPRODIDProperty, VcardSOUNDProperty, VcardUIDProperty, VcardVERSIONProperty, VcardVersion,
};

component!(
    VcardContact,
    "VCARD",
    VcardVersion,
    required_once: {
        version: VcardVERSIONProperty,
    },
    required_many: {
        full_name: VcardFNProperty,
    },
    optional_many: {
        member: VcardMEMBERProperty,
        photo: VcardPHOTOProperty,
        logo: VcardLOGOProperty,
        sound: VcardSOUNDProperty,
        key: VcardKEYProperty,
    },
    optional_once: {
        prodid: VcardPRODIDProperty,
        uid: VcardUIDProperty,
        n: VcardNProperty,
        bday: VcardBDAYProperty,
        anniversary: VcardANNIVERSARYProperty,
        kind: VcardKINDProperty,
    },
    components: {},
    extra_fields: {},
);

impl VcardContactBuilder {
    fn build_from_fields(
        VcardContactFields {
            version,
            prodid,
            full_name,
            member,
            photo,
            logo,
            sound,
            key,
            uid,
            n,
            bday,
            anniversary,
            kind,
            other_properties,
        }: VcardContactFields,
        _: &ParserOptions<VcardVersion>,
    ) -> Result<VcardContact, ParserError> {
        Ok(VcardContact {
            version,
            prodid,
            full_name,
            member,
            photo,
            logo,
            sound,
            key,
            uid,
            n,
            bday,
            anniversary,
            kind,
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
