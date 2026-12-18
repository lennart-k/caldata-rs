pub mod ical;
pub use ical::{IcalObjectParser, IcalParser};
pub mod vcard;
pub use vcard::VcardParser;

mod macros;
pub(crate) use macros::component;

use crate::ParserError;
use crate::parser::{ContentLine, ContentLineParser, ParserOptions};
use std::borrow::Cow;
use std::collections::HashMap;

/// An immutable interface for an Ical/Vcard component.
/// This is also implemented by verified components
pub trait Component: Clone {
    const NAME: &str;

    type Builder: ComponentMut;

    fn builder() -> Self::Builder {
        Default::default()
    }

    fn get_tzids(&self) -> impl Iterator<Item = &str>;
}

/// A mutable interface for an Ical/Vcard component.
///
/// It takes a `ContentLineParser` and fills the component with. It's also able to create
/// sub-component used by event and alarms.
pub trait ComponentMut: Component + Default {
    type Verified: Component<Builder = Self>;
    type VersionType: Sized + Eq;

    /// Add the givent sub component.
    fn add_sub_component<'a, T: Iterator<Item = Cow<'a, [u8]>>>(
        &mut self,
        name: &str,
        _line_parser: &mut ContentLineParser<'a, T>,
        _options: &ParserOptions<Self::VersionType>,
    ) -> Result<(), ParserError> {
        Err(ParserError::InvalidComponent(name.to_owned()))
    }

    /// Add the given property.
    fn add_content_line(&mut self, content_line: ContentLine) -> Result<(), ParserError>;

    fn build(
        self,
        options: &ParserOptions<Self::VersionType>,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
    ) -> Result<Self::Verified, ParserError>;

    /// Parse the content from `line_parser` and fill the component with.
    fn parse<'a, T: Iterator<Item = Cow<'a, [u8]>>>(
        &mut self,
        line_parser: &mut ContentLineParser<'a, T>,
        options: &ParserOptions<Self::VersionType>,
    ) -> Result<(), ParserError> {
        loop {
            let line = line_parser.next().ok_or(ParserError::NotComplete)??;

            match line.name.as_ref() {
                "END" => break,
                "BEGIN" => self.add_sub_component(&line.value, line_parser, options)?,
                _ => self.add_content_line(line)?,
            };
        }
        Ok(())
    }

    fn from_parser<'a, T: Iterator<Item = Cow<'a, [u8]>>>(
        line_parser: &mut ContentLineParser<'a, T>,
        options: &ParserOptions<Self::VersionType>,
    ) -> Result<Self, ParserError> {
        let mut out = Self::default();
        out.parse(line_parser, options)?;
        Ok(out)
    }
}

pub trait GetContentLines {
    type Property: Clone;

    fn get_named_content_line(&self, name: &str) -> Vec<Cow<'_, ContentLine>>;
}
