//! Rows of the unit catalog: what the standard catalog holds, a refused catalog text, a duration that is no unit.

use fs_object_unit::{Catalog, CatalogProblem, UnitRef};

fn unit(code: &str) -> UnitRef {
    UnitRef::parse(code).unwrap()
}

fn catalog() -> Catalog {
    Catalog::standard()
}

#[test]
fn the_shipped_catalog_reads_and_knows_its_base_units() {
    let catalog = catalog();
    assert!(catalog.knows(&unit("KGM")) && catalog.knows(&unit("C62")));
    assert!(!catalog.knows(&unit("ZZZ")));
    assert_eq!(catalog.unit(&unit("GRM")).unwrap().dimension(), "mass");
    assert_eq!(catalog.unit(&unit("GRM")).unwrap().symbol(), "g");
    assert!(catalog.codes().count() >= 20);
}

#[test]
fn a_catalog_text_that_is_no_catalog_is_refused() {
    let one = "[[unit]]\ncode=\"AA\"\ndimension=\"x\"\nname=\"a\"\nsymbol=\"a\"\nfactor=\"1\"\n";
    assert!(Catalog::parse(one).is_ok());
    for bad in [
        "",
        "not toml [",
        "version = \"0.1\"",
        &format!("{one}{one}"),
        &one.replace("factor=\"1\"", "factor=\"0\""),
        &one.replace("factor=\"1\"", "factor=\"1.5.5\""),
        &one.replace("factor=\"1\"", "factor=1"),
        &one.replace("code=\"AA\"", "code=\"aa\""),
        &one.replace("dimension=\"x\"\n", ""),
    ] {
        assert_eq!(Catalog::parse(bad), Err(CatalogProblem::Catalog), "{bad:?}");
    }
    assert!(Catalog::parse(&one.replace("factor=\"1\"", "factor=\"1/3\"")).is_ok());
}

#[test]
fn a_duration_is_no_unit_of_the_catalog() {
    let time =
        "[[unit]]\ncode=\"SEC\"\ndimension=\"time\"\nname=\"s\"\nsymbol=\"s\"\nfactor=\"1\"\n";
    assert_eq!(Catalog::parse(time), Err(CatalogProblem::Catalog));
    assert!(!Catalog::standard().knows(&unit("SEC")) && !Catalog::standard().knows(&unit("HUR")));
}

#[test]
fn every_unit_has_both_words_and_no_dimension_is_time() {
    let catalog = Catalog::standard();
    for code in catalog.codes() {
        let unit = catalog.unit(code).unwrap();
        assert!(!unit.name().is_empty(), "{code} has no English name");
        assert!(
            unit.name_de().is_some_and(|word| !word.is_empty()),
            "{code} has no German name"
        );
        assert_ne!(unit.dimension(), "time");
    }
}
