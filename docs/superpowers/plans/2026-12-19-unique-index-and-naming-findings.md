# Record: unique indices and naming patterns

Spec: [`docs/superpowers/specs/2026-12-19-unique-index-and-naming-findings-design.md`](../specs/2026-12-19-unique-index-and-naming-findings-design.md).

## Run

- Autonomous, on the branch `upgrade-spacetimedb-to-2.19.0`, after the run of [accessor instead of name](2026-12-19-accessor-instead-of-name.md): each green step is committed without a stop, and the whole range gets reviewed at the end.
- One report covers both runs.
- No push and no pull request: one pull request follows the last spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208).
- The local **SpacetimeDB** 2.19.0 server keeps running.

## Global constraints

- **A step's checks:** `./x.sh format`, then the gates that its change touches: `./x.sh unit-test` for the generator and the recorded output, `./x.sh test` for the runtime module.
- **A task's full gate:** `./x.sh format` changing nothing on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`.
- **Recorded output:** a moved snapshot or `.stderr` gets read in `git diff` before its commit. A snapshot that moves where the generated code shouldn't change is a finding: the anti-goal allows only the new uniqueness of a hash index over several columns.

## Tasks

### Task 1: `unique_index` on a single-column index is refused

- `unique_index(accessor = x)` that names an `index(...)` of `#[table]` over one column is refused, spanned at `x`. The fix names the column: `#[unique]` on it and the `unique_index` removed, or only the `unique_index` removed where the column already carries `#[unique]` or `#[primary_key]`, which makes the index unique already.
- Red first: a diagnostics test per fix.
- Produces for Task 2: the check of each `unique_index` against the table's indices, after `#[table]` is parsed, which the string literal's refusal joins.

### Task 2: `unique_index` with a string literal is refused

- `unique_index(accessor = "...")`, and the deprecated `unique_index(name = "...")`, is refused, spanned at the literal: `unique_index` takes the index's accessor, an identifier, not its canonical name, followed by the accessors of the table's indices.
- The parser keeps the literal until the table's indices are known.
- Red first: a diagnostics test per form.

### Task 3: `unique_index` makes a hash index over several columns unique

- The uniqueness check, its error and its experimental-feature note cover a hash index over several columns as they cover a B-tree one, and so do the refusals that read a unique multi-column index, such as `SetZero` on one of its columns.
- Red first: a snapshot fixture with a hash index over several columns that `unique_index` names, and a runtime group in which a second row with the same values is refused on create and on update.

### Task 4: The documentation of the generated names

- `docs/DOCUMENTATION.md`: the patterns of the method names say that a non-unique `index(...)` over one column takes its accessor, and the examples use accessors without `by_`; "Generated Trait Names Reference" becomes a table of method naming patterns without trait names, whose example `get_positions_by_id()` becomes `get_positions_by_player_id()`; the placeholders that call the table's accessor and plural accessor a name (`<table_name>`, `<singular_table_name>`, `<plural_table_name>`, `{SingularTableNamePascalCase}`, and "The table name used in trait names") name them by the accessor, as the rest of the document does with `{table}`, `{plural}` and `{Table}`.
- The section on unique multi-column indices names the kinds of index that `unique_index` takes: a B-tree or a hash index over several columns.

## Decisions

- The user's: `unique_index` refused on a single-column index, with the fix `#[unique]`, and supported on a hash index over several columns; a non-unique `index(...)` over one column keeps the methods named after its accessor, which the documentation describes.
- Mine: where the column of the single-column index already carries `#[unique]` or `#[primary_key]`, the fix is to remove the `unique_index` alone, since the index is unique already.
- Mine: the string literal is refused after `#[table]` is parsed, so that the message lists the accessors of the table's indices.
- Mine: the documentation of the kinds of index that `unique_index` takes goes with Task 4, beside the naming patterns, since it is one section's rewrite.

## Review focus

- `unique_index(accessor = by_email)` naming an `index(...)` over a `#[unique]` column `email`: refused with the fix to remove the `unique_index` alone, not to add `#[unique]`.
- `unique_index(accessor = "by_owner")` where an index has the canonical name `"by_owner"` and another accessor: the message lists the accessor to write.
- `on_delete = SetZero` on a column of a hash index over several columns that `unique_index` names: refused as on a B-tree one.
- Updating a row through its primary key to values that another row holds in a unique hash index over several columns: refused, as creating one is.
- A table with a unique hash index and a unique B-tree index over several columns: both checked, each with its own error.
