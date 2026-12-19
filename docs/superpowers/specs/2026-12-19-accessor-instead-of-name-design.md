# Accessor instead of name

The second spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [the upgrade to SpacetimeDB 2.19.0](2026-12-18-upgrade-to-spacetimedb-2-19-design.md), and part of [#114](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/114). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- **SpacetimeDB** 2 takes `accessor = ...` for the name that Rust code uses, and `name = "..."` for the canonical name that the database stores. **SpacetimeDSL**'s attributes take the accessor under `name`: `#[dsl(plural_name = ...)]` and `#[dsl(unique_index(name = ...))]`.
- `spacetimedsl_derive-input` calls an accessor a name, too: `Index::name`, `SpacetimeDBTable::singular_name`, `plural_name`, `ForeignKey::table_name` and `ReferencingTable::table_name`.
- `api::db::reducer::ScheduledReducer` names what a scheduled table calls, which can be a reducer or a procedure.

## Goals

- `#[dsl(plural_accessor = ...)]` and `#[dsl(unique_index(accessor = ...))]` are the documented forms.
- `plural_name` and `unique_index(name = ...)` keep working, deprecated: each use gets a deprecation warning at its key, which names its replacement, and a later release removes them.
- The repository's own code, its documentation, examples and tests, takes the `accessor` forms, apart from the tests that pin the deprecation.
- `spacetimedsl_derive-input` names each accessor an accessor, and a scheduled table's function a function.

## Non-goals

- Removing the `name` forms: a later release does.
- Canonical names in **SpacetimeDSL**'s own attributes or messages.

## Anti-goals

- A module that compiles with 0.29.0 and fails with 0.30.0 because of a `name` form.
- Generated code that differs between the two forms of one declaration.

## Constraints

- `./x.sh lint` denies warnings, so no crate of the repository may use a deprecated form outside the tests that pin it.
- A proc macro can't emit a warning on stable Rust: the warning is a generated use of a `#[deprecated]` item, spanned at the deprecated key.

## Approaches

### How the name forms are deprecated

- **A deprecation warning at each use, picked:** through [`proc-macro-warning`](https://crates.io/crates/proc-macro-warning), with the documentation and `docs/MIGRATION.md` besides.
- **Only the documentation:** rejected, since a deprecation that no compiler shows reaches only the readers of the migration notes.

### What gets renamed

- **The attributes' keys, the API's fields, `ScheduledReducer` and the generators' internal names, picked:** one word per concept in the code, the API and the documentation, with one migration for crates building on `spacetimedsl_derive-input`, which 0.30.0 breaks anyway.
- **Only `Index::name`:** rejected, since the other fields would keep calling accessors names.

## Design

- **Attributes:**
  - `#[dsl]` takes `plural_accessor` beside `plural_name`, and `unique_index(accessor = ...)` beside `unique_index(name = ...)`, with the same meaning.
  - Both forms in one declaration are refused, with the fix: remove the `name` form.
  - Each `name` form gets a deprecation warning, spanned at its key, through `proc-macro-warning`'s `FormattedWarning`, whose note names the replacement, such as "`plural_name` is deprecated: use `plural_accessor`".
  - The diagnostics name the `accessor` forms, the documented ones.
- **`spacetimedsl_derive-input`:**
  - `Index::name` becomes `Index::accessor`, `SpacetimeDBTable::singular_name` becomes `accessor`, the `plural_name` of `SpacetimeDSLTableKind::Normal` becomes `plural_accessor`, and the `table_name` of `ForeignKey` and of `ReferencingTable` becomes `table_accessor`.
  - `ScheduledReducer { reducer_path }` becomes `ScheduledFunction { function_path }`, and `SpacetimeDBTable::scheduled_reducer` becomes `scheduled_function`.
  - `SpacetimeDSLTable::deprecation_warnings: TokenStream` holds the warnings, which a crate emits once per table at module level, as it emits `pairing`.
- **Internal names:** the generators' `singular_table_name` and `plural_table_name` become `table_accessor` and `plural_accessor`, in a commit that holds nothing else.
- **The repository's code:** the documentation, `README.md`, the examples, the snapshot fixtures and the diagnostics tests take the `accessor` forms. No snapshot moves, since both forms generate the same code.
- **`docs/MIGRATION.md`,** 0.29 → 0.30: for modules, the deprecated forms and their replacements; for crates building on `spacetimedsl_derive-input`, the renamed fields and types, and `deprecation_warnings`.
- **`docs/DOCUMENTATION.md`:** the `accessor` forms throughout, and beside each, that the `name` form is deprecated and a later release removes it.

## Tests

- **Diagnostics:** a test per deprecated form, `plural_name` and `unique_index(name = ...)`, under `#![deny(deprecated)]`, which pins its warning and its span; a test per refusal of both forms in one declaration.
- **Snapshots:** a fixture with both deprecated forms, whose snapshots show the warnings and otherwise equal the `accessor` forms'.
- **Contract:** the data-transfer contract test destructures the renamed fields and reads `deprecation_warnings`.

## Left to the builder

- The names of the warning functions, unique per table and per form.
- The wording of the notes, the diagnostics and the documentation.
- The names of the test files and fixtures.
