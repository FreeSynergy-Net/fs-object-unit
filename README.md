# fs-object-unit

The unit of measure: a UN/ECE Recommendation 20 code (`KGM`, `GRM`, `C62`) as a kind of object, with the catalog of units as the DATA of this object (48 units: mass, volume with US and UK units, length, area, temperature, energy, power, pressure, speed, data, ratio, counts, packaging; English and German names, symbol, dimension, exact factor and offset) and the exact conversion, comparison and sum of amounts in units. The crate brings `UnitRef`, `UnitKind`, `Catalog`, `Unit`, `UnitProblem`, `CatalogProblem`. An object is made only through the contract: `Object::<UnitKind>::make(id, "GRM")`.

The kind declares: marking `Open`, sight everyone (a plain vocabulary kind), AI ceiling `Read`. A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`).

Not here: the number (`fs-object-amount`), an amount in a unit (`fs-object-quantity`), durations (`fs-core-time` spans; a catalog with the dimension `time` is refused), money.

AI participation: written with Claude Sonnet 5.5.
