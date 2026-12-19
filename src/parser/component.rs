use std::{borrow::Cow, marker::PhantomData};

use crate::{
    ContentLineParser, LineReader, ParserError,
    component::{Component, ComponentMut},
    parser::{BytesLines, ParserOptions},
};

pub struct ComponentParser<'a, C: Component, I: Iterator<Item = Cow<'a, [u8]>>> {
    line_parser: ContentLineParser<'a, I>,
    _t: PhantomData<C>,
    options: ParserOptions<<C::Builder as ComponentMut>::VersionType>,
}

impl<'a, C: Component> ComponentParser<'a, C, BytesLines<'a>> {
    /// Return a new `ComponentParser` from a `Reader`.
    pub fn from_slice(slice: &'a [u8]) -> Self {
        let line_reader = LineReader::from_slice(slice);
        let line_parser = ContentLineParser::new(line_reader);

        ComponentParser {
            line_parser,
            _t: Default::default(),
            options: Default::default(),
        }
    }

    pub fn with_version(mut self, version: <C::Builder as ComponentMut>::VersionType) -> Self {
        self.options.version = Some(version);
        self
    }

    pub fn with_options(
        mut self,
        options: ParserOptions<<C::Builder as ComponentMut>::VersionType>,
    ) -> Self {
        self.options = options;
        self
    }
}

impl<'a, C: Component, I: Iterator<Item = Cow<'a, [u8]>>> ComponentParser<'a, C, I> {
    /// Read the next line and check if it's a valid VCALENDAR start.
    #[inline]
    fn check_header(&mut self) -> Result<Option<()>, ParserError> {
        let line = match self.line_parser.next() {
            Some(val) => val.map_err(ParserError::ContentLineError)?,
            None => return Ok(None),
        };

        if line.name != "BEGIN"
            || !C::NAME.eq_ignore_ascii_case(&line.value)
            || !line.params.is_empty()
        {
            return Err(ParserError::MissingHeader);
        }

        Ok(Some(()))
    }

    pub fn expect_one(mut self) -> Result<<C::Builder as ComponentMut>::Verified, ParserError> {
        let item = self.next().ok_or(ParserError::EmptyInput)??;
        if self.next().is_some() {
            return Err(ParserError::TooManyComponents);
        }
        Ok(item)
    }
}

impl<'a, C: Component, I: Iterator<Item = Cow<'a, [u8]>>> Iterator for ComponentParser<'a, C, I> {
    type Item = Result<<C::Builder as ComponentMut>::Verified, ParserError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.check_header() {
            Ok(res) => res?,
            Err(err) => return Some(Err(err)),
        };

        let mut comp = C::Builder::default();
        let result = match comp.parse(&mut self.line_parser, &self.options) {
            Ok(_) => comp.build(&self.options, None),
            Err(err) => Err(err),
        };

        Some(result)
    }
}
