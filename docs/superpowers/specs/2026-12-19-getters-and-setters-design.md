# Getters and setters

A small spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [unique indices and naming patterns](2026-12-19-unique-index-and-naming-findings-design.md), and part of [#114](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/114). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- "Accessor" names two things: what **SpacetimeDB** 2 calls one, the name of a table or an index in Rust code, which [accessor instead of name](2026-12-19-accessor-instead-of-name-design.md) made **SpacetimeDSL**'s word, and the getters, mut getters and setters of a column.
- The second meaning stands in `docs/DOCUMENTATION.md`'s "Accessor Methods (Getters/Setters)" and "Automatic accessors", `README.md`'s "Automatic Accessors", `spacetimedsl_derive`'s private `output::accessor` with its `Accessor` enum, a few doc comments, and the fixture `restricted_accessor_visibility.rs`.

## Goals

- "Accessor" means only the name of a table or an index.
- The methods of a column are its getters and setters, mut getters included, in the documentation, `README.md` and the code.

## Non-goals

- Renaming the API's types of these methods, `api::dsl::getter::Getter`, `MutGetter` and `Setter`, which say getter and setter already.
- Changing what the generator emits.

## Anti-goals

- A moved snapshot, or a link that no heading answers.

## Approaches

- **The second meaning renamed in the documentation, `README.md` and the code, picked by you** (the report's question 1, `a`): one word per concept, since both meanings meet in the same files, such as `spacetimedsl_derive`'s `output.rs`.
- **An issue for later:** declined.
- **Both meanings kept:** declined.

## Design

- **Documentation:** "## Accessor Methods (Getters/Setters)" becomes "## Getters and Setters", and "**Automatic accessors** (getters, setters, mut-getters)" becomes "**Automatic getters and setters** (getters, mut getters and setters)". `README.md`'s "🔄 Automatic Accessors" becomes "🔄 Automatic Getters and Setters", linking the new heading.
- **`spacetimedsl_derive`:** the private module `output::accessor` becomes `output::getter_or_setter`, its `Accessor` becomes `GetterOrSetter`, and its `AccessorDefinition` becomes `GetterOrSetterDefinition`; `output.rs`'s doc comments say getters and setters.
- **`spacetimedsl_derive-input`:** the doc comments of `internal::dsl::method::naming`, `api::runtime::wrapper_trait_import` and `api::rust::visibility::RustVisibility` say getters and setters.
- **Tests:** the fixture `restricted_accessor_visibility.rs` becomes `restricted_setter_and_mut_getter_visibility.rs`, since only a setter and a mut getter take a restricted visibility, and its snapshots move unchanged; the doc comment of `rejected_first_table_of_a_struct_with_two_tables.rs` says getters and setters.
- **`docs/MIGRATION.md`:** no note, since nothing public changes.

## Tests

- No snapshot changes, and the full gate passes.

## Left to the builder

- The wording of the doc comments.
