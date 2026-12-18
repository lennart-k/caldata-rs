#[cfg(not(tarpaulin_include))]
use crate::{
    component::component,
    parser::{ContentLine, ParserError},
    property::IcalUIDProperty,
};
use crate::{parser::ParserOptions, property::IcalVersion};

component!(
    IcalFreeBusy,
    "VFREEBUSY",
    ContentLine,
    IcalVersion,
    required_once: {
        uid: IcalUIDProperty,
    },
    required_many: {
    },
    optional_many: {
    },
    optional_once: {
    },
    components: {},
    extra_fields: {},
);

impl IcalFreeBusyBuilder {
    fn build_from_fields(
        IcalFreeBusyFields {
            uid,
            other_properties,
        }: IcalFreeBusyFields,
        _: &ParserOptions<IcalVersion>,
    ) -> Result<IcalFreeBusy, ParserError> {
        Ok(IcalFreeBusy {
            uid,
            other_properties,
        })
    }
}
