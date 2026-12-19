use crate::parser::ContentLine;

mod ical;
pub use ical::*;

mod vcard;
pub use vcard::*;

pub trait DefaultValueTypeResolver {
    type ValueType: for<'a> From<&'a str>;

    fn resolve_default_value_type(&self, name: &str) -> Option<Self::ValueType>;

    fn resolve_value_type(&self, content_line: &ContentLine) -> Option<Self::ValueType> {
        content_line
            .params
            .get_value_type()
            .map(From::from)
            .or_else(|| self.resolve_default_value_type(&content_line.name))
    }
}
