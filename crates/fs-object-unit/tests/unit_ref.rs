//! Rows of the unit code: a UN/ECE Recommendation 20 code by shape.

use fs_object_unit::{UnitProblem, UnitRef};

#[test]
fn a_unit_is_a_rec_20_code_by_shape() {
    for ok in ["KGM", "GRM", "LTR", "C62", "H87", "MLT", "AN", "A1"] {
        assert_eq!(UnitRef::parse(ok).unwrap().as_str(), ok);
    }
    assert_eq!(UnitRef::parse(""), Err(UnitProblem::Empty));
    assert_eq!(UnitRef::parse("KGMS"), Err(UnitProblem::TooLong));
    assert_eq!(UnitRef::parse("kgm"), Err(UnitProblem::Character));
    assert_eq!(UnitRef::parse("K G"), Err(UnitProblem::Character));
    assert_eq!(UnitRef::parse("K"), Err(UnitProblem::TooShort));
}
