use crate::parser::ContentLine;

mod ical;
pub use ical::*;

mod vcard;
pub use vcard::*;

pub trait DefaultValueTypeResolver {
    type ValueType;

    fn resolve_default_value_type(&self, name: &str) -> Option<Self::ValueType>;
}
