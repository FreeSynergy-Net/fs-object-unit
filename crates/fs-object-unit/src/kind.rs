//! `UnitKind`: the kind of object "unit".
//!
//! Pattern: Template method with a sealed call - the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{UnitProblem, UnitRef};

/// The kind of object "unit". Make one with `Object::<UnitKind>::make(id, "GRM")`. Whether the code is a unit of the catalog is the
/// catalog's answer ([`crate::Catalog::knows`]); the kind checks the shape.
#[derive(Clone, Copy, Debug)]
pub struct UnitKind;

impl Declared for UnitKind {
    const NAME: &'static str = "unit";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Everyone;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for UnitKind {
    type Value = UnitRef;
    type Problem = UnitProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<UnitRef, UnitProblem> {
        UnitRef::parse(raw)
    }

    fn text(value: &UnitRef) -> String {
        value.as_str().to_owned()
    }
}
