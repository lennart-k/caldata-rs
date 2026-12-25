use std::{collections::HashMap, str::FromStr};

use crate::{
    ParserError,
    generator::Emitter,
    parser::ContentLine,
    property::{DefaultValueTypeResolver, IcalVersion},
};

pub trait ParseProp<V: DefaultValueTypeResolver>: Sized {
    fn parse_prop(
        prop: &ContentLine,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        version: &V,
    ) -> Result<Self, ParserError>;
}

impl<V: DefaultValueTypeResolver> ParseProp<V> for String {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &V,
    ) -> Result<Self, ParserError> {
        Ok(prop.value.to_owned())
    }
}

impl ParseProp<IcalVersion> for crate::rrule::RRule<crate::rrule::Unvalidated> {
    fn parse_prop(
        prop: &ContentLine,
        _timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        _version: &IcalVersion,
    ) -> Result<Self, ParserError> {
        Ok(crate::rrule::RRule::from_str(&prop.value)?)
    }
}

impl<T: ParseProp<V>, V: DefaultValueTypeResolver> ParseProp<V> for Vec<T> {
    fn parse_prop(
        prop: &ContentLine,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
        version: &V,
    ) -> Result<Self, ParserError> {
        let mut out = vec![];
        for value in prop.value.trim_end_matches(',').split(',') {
            let content_line = ContentLine {
                name: prop.name.to_owned(),
                params: prop.params.to_owned(),
                value: value.to_owned(),
            };
            out.push(T::parse_prop(&content_line, timezones, version)?);
        }
        Ok(out)
    }
}

pub trait NamedProperty: Sized + Emitter + GetTzid {
    const NAME: &'static str;
    type VersionType: DefaultValueTypeResolver;

    fn parse_prop(
        prop: ContentLine,
        version: &Self::VersionType,
        timezones: Option<&HashMap<String, Option<chrono_tz::Tz>>>,
    ) -> Result<Self, ParserError>;

    fn utc_or_local(self) -> Self;
}

pub trait GetTzid {
    fn get_tzid(&self) -> Option<&str>;
}

impl GetTzid for ContentLine {
    fn get_tzid(&self) -> Option<&str> {
        self.params.get_tzid()
    }
}

macro_rules! property {
    ($name:literal, $version_type:ty, $prop:ty) => {
        impl $crate::parser::NamedProperty for $prop {
            const NAME: &'static str = $name;
            type VersionType = $version_type;

            #[inline]
            fn parse_prop(
                prop: crate::parser::ContentLine,
                version: &Self::VersionType,
                timezones: Option<&std::collections::HashMap<String, Option<chrono_tz::Tz>>>,
            ) -> Result<Self, crate::parser::ParserError> {
                Ok(Self(
                    crate::parser::ParseProp::parse_prop(&prop, timezones, version)?,
                    prop.params,
                ))
            }

            #[inline]
            fn utc_or_local(self) -> Self {
                let Self(val, mut params) = self;
                params.remove("TZID");
                Self(crate::types::Value::utc_or_local(val), params)
            }
        }

        impl $crate::parser::GetTzid for $prop {
            #[inline]
            fn get_tzid(&self) -> Option<&str> {
                self.1.get_tzid()
            }
        }

        impl $crate::generator::Emitter for $prop {
            fn generate<W: ::std::fmt::Write>(&self, i: &mut W) -> ::std::fmt::Result {
                {
                    use ::std::fmt::Write;
                    let mut w = $crate::generator::LineWriter::new(i);
                    w.write_str($name)?;
                    let Self(inner, params) = self;
                    if !params.is_empty() {
                        w.write_char($crate::PARAM_DELIMITER)?;
                        params.generate(&mut w)?;
                    }
                    w.write_char($crate::VALUE_DELIMITER)?;
                    $crate::types::Value::generate(inner, &mut w)?;
                }
                i.write_str("\r\n")?;
                Ok(())
            }
        }
    };

    ($name:literal, $version_type:ident, $prop:ident, $inner:ty) => {
        #[derive(Debug, Clone, PartialEq, Eq, derive_more::From)]
        pub struct $prop(pub $inner, pub crate::parser::ContentLineParams);
        crate::parser::property!($name, $version_type, $prop);

        impl From<$prop> for crate::parser::ContentLine {
            fn from(prop: $prop) -> Self {
                let $prop(inner, params) = prop;
                crate::parser::ContentLine {
                    name: $name.to_owned(),
                    params,
                    value: crate::types::Value::generate_string(&inner),
                }
            }
        }
    };
}
pub(crate) use property;
