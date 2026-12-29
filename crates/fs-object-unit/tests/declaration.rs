//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_unit::UnitKind;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_unit_kind() {
    assert_eq!(
        declaration_of::<UnitKind>(),
        Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::Read)
    );
    assert_eq!(UnitKind::VERSION, 1);
    assert_eq!(UnitKind::NAME, "unit");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<UnitKind>::make(id(), "GRM").is_ok());
    assert!(Object::<UnitKind>::make(id(), "kgm").is_err());
    assert!(Object::<UnitKind>::make(id(), "").is_err());
}
