# Upgrade to SpacetimeDB 2.19.0, with the paired unique index and tiered storage

The first spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208). The others follow on the same branch, in this order: module unit testing ([#209](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/209)), typed environment variables ([#212](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/212)), outboxes ([#210](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/210)), file storage ([#211](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/211)) and migrations ([#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213)). **SpacetimeDSL** 0.30.0 releases them together, after the last one.

## Why

- **SpacetimeDSL** requires `spacetimedb = "=2.17.0"`, so a module on **SpacetimeDSL** can't use **SpacetimeDB** 2.19.0 anywhere, not even outside its `#[dsl]` tables.
- [`spacetime-bindings-macro-input`](https://crates.io/crates/spacetime-bindings-macro-input) 2.10.1 refuses what **SpacetimeDB** 2.x accepts on a table: `cache_policy = ...` with "expected one of", and `name = "..."` on a table or an index with ``expected `,` ``, because it skips `name` without reading its value. Version 2.19.0 parses both.
- [#174](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/174): a `#[unique]` or `#[primary_key]` column paired with an `index(...)` on it alone fails inside the expansion. **SpacetimeDB** names the table handle's method of that index after the column, such as `name()`, while **SpacetimeDSL** calls the accessor, such as `by_name()`.

## Goals

- **SpacetimeDSL** builds on **SpacetimeDB** 2.19.0 and `spacetime-bindings-macro-input` 2.19.0, at version 0.30.0.
- `#[dsl]` accepts `cache_policy = ...` and `name = "..."` on a table and on its indices, and passes them on to **SpacetimeDB** unchanged.
- A table with a paired unique index compiles, and the DSL methods of that index work, on the table's handle and on a view's.

## Non-goals

- The other features of **SpacetimeDB** 2.19.0, which the later specs handle. Until then, an outbox table and a `FileRef` key column pass the parser and fail inside the expansion, as no release happens before the last spec.
- Mirroring `cache_policy` or the canonical names in `spacetimedsl_derive-input`, until a crate building on it needs one.

## Anti-goals

- Refusing an input that **SpacetimeDB** accepts.
- Renaming a DSL method of a table that compiles today.

## Constraints

- Every input that **SpacetimeDB** accepts, **SpacetimeDSL** accepts, or refuses with a diagnostic that names the fix.
- Every public field of `spacetimedsl_derive-input`'s `api` belongs to its semver contract, so a new one gets a note in `docs/MIGRATION.md` for the crates that destructure its type.
- The runtime gate publishes to a local **SpacetimeDB** server of 2.19.0. CI installs the latest CLI on each run.

## Approaches

### The paired unique index

- **Support, picked:** the generated code calls the method that **SpacetimeDB** generates for the index, which `IndexArg::table_handle_method` of the input crate gives.
- **Refusal** of a `#[unique]` or `#[primary_key]` column with an `index(...)` on it alone, the other option of #174: rejected, since it refuses what **SpacetimeDB** accepts.

### The names of a paired index's DSL methods

- **After the table handle's method, picked:** such as `get_thing_by_name`, as for a `#[unique]` column without an `index(...)`.
- **After the accessor:** such as `get_thing_by_by_name`. Rejected: the lookup of a wrapper already calls `get_<table>_by_<primary key column>`, so a primary key paired with `index(accessor = by_id, ...)` wouldn't compile, and the name doesn't read as English.
- Neither renames a method that compiles today: the two differ only for a paired index, which never compiled.

### The new table arguments in `spacetimedsl_derive-input`

- **Left out until a crate needs one, picked:** no public field that nothing reads.
- **Mirrored as `scheduled_reducer` is:** rejected for now, since it adds three public fields, `cache_policy`, the table's canonical name and each index's, that **SpacetimeDSL** never reads.

## Design

- **Bumps:** `spacetimedb` and `spacetime-bindings-macro-input` to `=2.19.0`, and **SpacetimeDSL**'s crates to 0.30.0, in the files that [#207](https://github.com/tamaro-skaljic/SpacetimeDSL/pull/207) changed.
- **Recorded diagnostics:** `wrapper_optional_unique_index.stderr` gets regenerated, since the note of `FilterableValue` now names `FileId` and `FileRef`.
- **`api::db::index::Index`** gains `table_handle_method: Ident`, which `Index::map` takes from `IndexArg::table_handle_method`, while `Index::name` stays the accessor.
- **The generated code** takes `table_handle_method` wherever it calls an index's method on a table handle or on a view handle, and wherever it builds a DSL method's name from an index.
- **`docs/MIGRATION.md`,** in a section 0.29 → 0.30 for crates building on `spacetimedsl_derive-input`: `Index::table_handle_method`, what it holds, and when it differs from `Index::name`.
- **`docs/DOCUMENTATION.md`:** the versions; `cache_policy` and `name` in the table options; and, beside the methods of a unique column, that a paired index's methods take the column's name.

## Tests

- **Snapshots:** a `#[unique]` column paired with an `index(...)`, a `#[primary_key]` column paired with one, and a table that carries `cache_policy` and canonical names on itself and on an index.
- **Runtime:** a group that creates a row, finds, updates and deletes it through the paired unique index, and reads it through the read-only DSL of a view; and a table that carries `cache_policy` and canonical names, whose group creates and reads a row.
- **No diagnostics:** nothing new is refused.

## Left to the builder

- The names of the fixtures, the tables and the groups, and whether one fixture carries both paired shapes.
- Which cache policy the runtime table takes.
- The wording of the documentation.
