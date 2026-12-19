# Unique indices and naming patterns: the first review's findings

The third spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [accessor instead of name](2026-12-19-accessor-instead-of-name-design.md). It fixes what the final review of [the upgrade to SpacetimeDB 2.19.0](2026-12-18-upgrade-to-spacetimedb-2-19-design.md) found outside that spec's range, before **SpacetimeDSL** 0.30.0.

## Why

- `#[dsl(unique_index(accessor = ...))]` naming a single-column index, or a hash index over several columns, is accepted and does nothing: the uniqueness check covers B-tree indices over several columns only.
- `unique_index(accessor = "...")` with a string literal, such as a canonical name, fails with syn's bare "expected identifier".
- `docs/DOCUMENTATION.md` doesn't say that a non-unique `index(...)` over one column in `#[table]` gives methods named after its accessor, such as `get_shelved_books_by_by_shelf`.
- Its "Generated Trait Names Reference" names traits that don't exist, since the DSL methods are inherent methods.

## Goals

- Every `unique_index` either makes its index unique or is refused with a diagnostic that names the fix.
- The documentation describes the generated names as they are.

## Non-goals

- Renaming the methods of a non-unique `index(...)` over one column: they compile today.

## Anti-goals

- Any change to what a compiling table generates, apart from the new uniqueness of a hash index over several columns.

## Approaches

### `unique_index` on an index that it doesn't make unique

- **Refused on a single-column index, supported on a hash index over several columns, picked:** **SpacetimeDB** makes a single-column index unique itself, through `#[unique]` on its column, while a hash index over several columns answers the check's lookup with all its columns as a B-tree does, as the runtime group of hash indices shows.
- **Refused on both:** rejected, since the hash index needs nothing but the check.

### A non-unique `index(...)` over one column in `#[table]`

- **Documented as it is, picked:** with examples that suggest an accessor without `by_`.
- **Named after the column:** rejected, since it renames compiling methods.

## Design

- **A single-column index:** `unique_index(accessor = x)` naming one is refused, spanned at `x`, with the fix: `#[unique]` on its column, and the `unique_index` removed.
- **A hash index over several columns:** `unique_index` makes it unique, with the same check as a B-tree's.
- **A string literal:** `unique_index(accessor = "...")`, and the deprecated `name = "..."`, is refused, spanned at the literal: `unique_index` takes the index's accessor, an identifier, not its canonical name, followed by the table's accessors.
- **`docs/DOCUMENTATION.md`:**
  - The patterns of the method names say that a non-unique `index(...)` over one column takes its accessor, and the examples use accessors without `by_`.
  - "Generated Trait Names Reference" becomes a table of method naming patterns, without trait names, and its example `get_positions_by_id()` becomes `get_positions_by_player_id()`.
  - The section on unique multi-column indices names the kinds of index that `unique_index` takes.

## Tests

- **Diagnostics:** `unique_index` on a single-column index; `unique_index` with a string literal.
- **Snapshots:** a hash index over several columns that `unique_index` names.
- **Runtime:** the hash index over several columns refuses a second row with the same values.

## Left to the builder

- The wording of the diagnostics and the documentation.
- The names of the test files, fixtures and tables.
