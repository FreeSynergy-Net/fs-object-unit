//! `UnitRef` as serde text (feature `serde`): the string the type writes (`GRM`); reading goes through the parser.
//!
//! Pattern: Adapter - written by hand, so no unit code can be built around its checks.

use std::fmt;

use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::UnitRef;

impl Serialize for UnitRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

struct Text;

impl Visitor<'_> for Text {
    type Value = UnitRef;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a unit code of UN/ECE Recommendation 20 (`GRM`)")
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<UnitRef, E> {
        UnitRef::parse(text).map_err(|problem| E::custom(problem.word()))
    }
}

impl<'de> Deserialize<'de> for UnitRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Text)
    }
}
