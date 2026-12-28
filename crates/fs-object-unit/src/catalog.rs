//! The unit catalog: what the units are, read from data.
//!
//! Pattern: Registry as DATA - a new unit is a new entry in the data file, never code. The catalog answers whether a code is a
//! unit (the code type itself checks only the shape).

use std::collections::BTreeMap;

use fs_object_amount::Amount;

use crate::rational::Fraction;
use crate::{CatalogProblem, UnitRef};

/// The standard catalog shipped with the crate.
const STANDARD: &str = include_str!("../data/units.toml");

/// One unit of the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub(crate) dimension: String,
    pub(crate) name: String,
    pub(crate) name_de: Option<String>,
    pub(crate) symbol: String,
    pub(crate) factor: Fraction,
    pub(crate) offset: Fraction,
}

impl Unit {
    /// The dimension: the units of one dimension convert into each other.
    #[must_use]
    pub fn dimension(&self) -> &str {
        &self.dimension
    }

    /// The English name (a text object later).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The German name, when the catalog has one (a text object later).
    #[must_use]
    pub fn name_de(&self) -> Option<&str> {
        self.name_de.as_deref()
    }

    /// The symbol.
    #[must_use]
    pub fn symbol(&self) -> &str {
        &self.symbol
    }
}

/// The units by code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    units: BTreeMap<UnitRef, Unit>,
}

fn text<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, CatalogProblem> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or(CatalogProblem::Catalog)
}

/// `a` or `a/b`, each an exact amount.
fn fraction(text: &str) -> Result<Fraction, CatalogProblem> {
    let part = |text: &str| {
        Amount::parse(text)
            .ok()
            .and_then(Fraction::of_amount)
            .ok_or(CatalogProblem::Catalog)
    };
    match text.split_once('/') {
        None => part(text),
        Some((top, bottom)) => part(top)?.div(part(bottom)?).ok_or(CatalogProblem::Catalog),
    }
}

impl Catalog {
    /// The standard catalog of the crate.
    ///
    /// # Panics
    /// Never for the shipped data (a test reads it).
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(STANDARD).expect("the shipped catalog is valid")
    }

    /// A catalog read from TOML text: `version` and a list `[[unit]]` of `code`, `dimension`, `name`, `symbol`, `factor`, and an
    /// optional `offset` and `name_de`.
    ///
    /// # Errors
    /// [`CatalogProblem::Catalog`] for text that is no TOML, a missing or mistyped field, a code that is no unit code shape, an
    /// amount that is no exact decimal, a factor of 0, or a code twice.
    pub fn parse(text_of_catalog: &str) -> Result<Self, CatalogProblem> {
        let table: toml::Table = text_of_catalog
            .parse()
            .map_err(|_| CatalogProblem::Catalog)?;
        let list = table
            .get("unit")
            .and_then(toml::Value::as_array)
            .ok_or(CatalogProblem::Catalog)?;
        let mut units = BTreeMap::new();
        for entry in list {
            let entry = entry.as_table().ok_or(CatalogProblem::Catalog)?;
            let code = UnitRef::parse(text(entry, "code")?).map_err(|_| CatalogProblem::Catalog)?;
            let factor = fraction(text(entry, "factor")?)?;
            if factor == Fraction::ZERO {
                return Err(CatalogProblem::Catalog);
            }
            let offset = match entry.get("offset") {
                None => Fraction::ZERO,
                Some(value) => fraction(value.as_str().ok_or(CatalogProblem::Catalog)?)?,
            };
            let dimension = text(entry, "dimension")?;
            // A duration is a span of `fs-core-time`, never a unit of this catalog.
            if dimension == "time" {
                return Err(CatalogProblem::Catalog);
            }
            let unit = Unit {
                dimension: dimension.to_owned(),
                name: text(entry, "name")?.to_owned(),
                name_de: match entry.get("name_de") {
                    None => None,
                    Some(value) => Some(value.as_str().ok_or(CatalogProblem::Catalog)?.to_owned()),
                },
                symbol: text(entry, "symbol")?.to_owned(),
                factor,
                offset,
            };
            if units.insert(code, unit).is_some() {
                return Err(CatalogProblem::Catalog);
            }
        }
        Ok(Self { units })
    }

    /// The unit with this code.
    #[must_use]
    pub fn unit(&self, code: &UnitRef) -> Option<&Unit> {
        self.units.get(code)
    }

    /// Whether the catalog knows the code.
    #[must_use]
    pub fn knows(&self, code: &UnitRef) -> bool {
        self.units.contains_key(code)
    }

    /// The codes, in order.
    pub fn codes(&self) -> impl Iterator<Item = &UnitRef> {
        self.units.keys()
    }
}
