# Issue 208, specs 2 and 3: accessor instead of name, and unique indices and naming patterns, the report

**Table of Contents:**

- [Skipped changes](#skipped-changes)
- [What was built](#what-was-built)
  - [Spec 2: accessor instead of name](#spec-2-accessor-instead-of-name)
  - [Spec 3: unique indices and naming patterns](#spec-3-unique-indices-and-naming-patterns)
- [What the review found](#what-the-review-found)
  - [Spec 2](#spec-2)
  - [Spec 3](#spec-3)
- [Rulings I made](#rulings-i-made)
  - [Spec 2](#spec-2-1)
  - [Spec 3](#spec-3-1)
- [Questions](#questions)
  - [1. "Accessor" for getters and setters](#1-accessor-for-getters-and-setters)
- [Left in place](#left-in-place)
- [Next](#next)

**Answer Template:**

```md
# Everything

As you recommended.

Yes, but:

## 1. "Accessor" for getters and setters

Yes, your recommended `a`, but

> TODO

TODO

---

TODO
```

## Skipped changes

None: nothing came up that only you could decide. One question, about a word that both runs' reviews met outside the specs, follows below.

## What was built

On `upgrade-spacetimedb-to-2.19.0`, all committed, neither pushed nor in a pull request, since one pull request follows the last spec.

### Spec 2: accessor instead of name

- `b20e6b1`: `#[dsl]` takes `plural_accessor = ...` and `unique_index(accessor = ...)` beside `plural_name = ...` and `unique_index(name = ...)`. One argument in both forms is refused at the deprecated one. A diagnostic that asks for a key names its `accessor` form, and one about a key names it the way the declaration writes it.
- `19a995c`: the repository's code, documentation, examples and tests write the `accessor` forms. No snapshot moved.
- `2ef38e5`: each deprecated form gets a deprecation warning at its key, such as "`plural_name` is deprecated: use `plural_accessor = seats`", through `proc-macro-warning`. `SpacetimeDSLTable::deprecation_warnings` holds them for crates building on `spacetimedsl_derive-input`.
- `d1b7792`: the API calls an accessor an accessor: `Index::accessor`, `SpacetimeDBTable::accessor`, `plural_accessor`, `table_accessor`, and `api::db::function::ScheduledFunction { function_path }` for `ScheduledReducer { reducer_path }`, since a scheduled table can call a procedure.
- `855bc21`: the generators' internal `singular_table_name` and `plural_table_name` are `table_accessor` and `plural_accessor`, in a commit of their own.
- `cc9cafe`, `b8c46ef`, `5af3baa`, `235e126`: the fixes of its final review.

### Spec 3: unique indices and naming patterns

- `3a620e9`: the record of the run.
- `a5853fa`: `unique_index` naming an index over one column, which it ignored, is refused with the fix `#[unique]` on that column, or only the removal where the column is unique already.
- `2b311f1`: a string in `unique_index(...)`, such as a canonical name, is refused with the accessor to write, or with the table's accessors where the string matches no index.
- `910b236`: a hash index over several columns becomes unique through `unique_index`, with the check and the error of a B-tree one. A runtime group shows it on a school timetable.
- `c4b04e8`: `docs/DOCUMENTATION.md`'s "Generated Names Reference" holds the method naming patterns without the traits that don't exist, and says that a non-unique index's methods take its accessor.

- `a6baa96`, `013e82e`, `6c2ef0e`: the fixes of its final review.

Gates on `6c2ef0e`:

- `./x.sh lint`: clean.
- `./x.sh unit-test`: 69 snapshot, contract and comparison tests, and every recorded diagnostic.
- `./x.sh test`: every runtime group, the timetable's included, on a local SpacetimeDB 2.19.0 server.

## What the review found

### Spec 2

Two fresh reviewers, one per part of the 3,156 changed lines. No Critical or Important finding.

- **Minor, all fixed:**
  - An incomplete `unique_index(accessor = )` underlined the whole attribute rather than the missing accessor (`cc9cafe`).
  - Tests: the deprecated form in the singleton and `SetZero` refusals, a contract test that could pass without asserting, an automatic comparison of what both forms generate, and two test names (`b8c46ef`).
  - Code: an `expect` that tied the column parser to an invariant kept elsewhere, "TableName must be set" in the `table = ...` refusals, now "TableAccessor", and compound internal names and enum variants that kept the old words (`b8c46ef`, `5af3baa`).
  - Documentation: `docs/MIGRATION.md`'s heading and links, and that the warning fails a build that denies warnings; an example's `plural_accessor`; two sentences that called accessors names (`235e126`).
- **Left unread:** the parts of `docs/DOCUMENTATION.md` that the range didn't touch, and the history in `docs/MIGRATION.md`, which a reviewer searched by keyword only.

### Spec 3

One fresh reviewer, for the 1,549 changed lines. No Critical finding.

- **Important, fixed:** `docs/MIGRATION.md` had no notes for what this run changes in code that compiled in 0.29: `unique_index` on an index over one column is rejected, and a hash index over several columns made unique finds or deletes one row through its methods, refuses duplicates, and rejects `SetZero` on its columns (`6c2ef0e`).
- **Minor, all fixed:**
  - The refusals offered accessors that `unique_index` refuses next: a string that names an index over one column gets that index's fix now, and the lists name the indices over several columns alone (`a6baa96`).
  - Tests: a quoted accessor (`a6baa96`), and an update that keeps its own values in the unique hash index, in the runtime group (`013e82e`).
  - Documentation: the naming reference gained the soft-delete and singleton methods, two placeholders that had drifted were fixed, the rules of `unique_index` stand in a list, and a stale doc comment and two fixtures' doc comments say what is true (`013e82e`, `6c2ef0e`).
- **Left unread:** nothing.

## Rulings I made

### Spec 2

- The deprecated keys are matched before `match_meta!`, so that its lists of the known keys in a refusal leave them out.
  - Those lists would name the deprecated keys too.
- `unique_index()` gets the refusal "IndexAccessor must be set", which syn's refusal of an empty list preempted before.
  - An empty list would get syn's "unexpected end of input" back.
- The `SetZero` refusal on a column of a unique multi-column index names its `unique_index(...)` the way the declaration writes it, so the declared unique indices reach the foreign key parser.
  - Plumbing through three parsers, which a message naming `accessor` whatever the declaration wrote would save.
- Each warning's anonymous `const` block allows clippy's `let_unit_value`, which clippy reported at the user's key when a module kept a deprecated form.
  - Such a module would see a second, confusing lint at its key.
- `api::db::reducer` is `api::db::function`.
  - A module path that crates building on `spacetimedsl_derive-input` import.
- Of the internal names that hold an accessor, `singular_table_name`, `plural_table_name` and their compound forms were renamed, while `referencing_table_name`, `referenced_table_name` and the `table_name` parameters keep theirs.
  - Those names still call an accessor a name.
- `examples/complete` and `CODE_QUALITY_REPORT.md` keep the deprecated forms: the first is a frozen plan pinned to 0.18.1, the second a dated report.
  - An agent that reads that corpus would write the deprecated forms.
- `docs/DOCUMENTATION.md`'s table of DSL mistakes gets no row for the deprecated forms, which the sentence beside each `accessor` form states.
  - An agent that scans only that table would miss the deprecation.
- The warning item's edge cases stand: `#[allow(deprecated)]` on the struct doesn't silence it, while one on the module does, and `#![forbid(dead_code)]` turns it into an error.
  - A module with those attributes fails or warns until it writes the replacement that the warning names.

### Spec 3

- `unique_index` on an index over one column gets one fix for every such index, an `#[index]` on a field included: `#[unique]` on its column, which SpacetimeDB pairs with the index.
  - An `#[index]` on a field might read better as "replace it with `#[unique]`".
- A string that is an index's canonical name or accessor gets the one accessor to write, rather than the table's accessors, which the spec asked for in every case.
  - The matching case would also want the list.
- A string that is one index's accessor and another index's canonical name gets the fix of the index declared first.
  - The other index's fix, where the declaration meant that one.
- `plural_accessor = "..."` keeps syn's bare "expected identifier", since the spec covered only `unique_index`.
  - A string there gets no refusal that names the fix.
- `single_column_of` stands in two modules, over the input crate's index type and over the API's.
  - Two copies of a small helper; one goes once your input crate makes its private `IndexArg::single_column` public in a release.

## Questions

### 1. "Accessor" for getters and setters

Both runs' reviewers found "accessor" in a second meaning: the getters and setters of a column. It stands in `docs/DOCUMENTATION.md`'s "Accessor Methods (Getters/Setters)", `README.md`'s "Automatic Accessors", `spacetimedsl_derive`'s `mod accessor` with `Accessor::Getter`, and a few comments. These specs made "accessor" the word for what SpacetimeDB 2 calls one, the name of a table or an index in Rust code.

- a. A small spec renames the second meaning to "getters and setters", in the documentation, `README.md` and the code, before 0.30.0.
- b. An issue records it for later.
- c. Both meanings stay.

My recommendation: a.

One word per concept, and both meanings now meet in the same files, such as `spacetimedsl_derive`'s `output.rs`.

## Left in place

- The local SpacetimeDB server keeps running for the next specs: the task that ran it was stopped before the 07:02 wake-up, and you had me start it again, so the final gate of spec 3 ran on it.
- The spike's worktree stays for the spec on module unit testing.
- The designs and records stay in `docs/superpowers` until the branch is merged.
- The reviewers' reports and the runs' ledgers: `.tmp/issue-208-spec-2-reviews` and `.tmp/issue-208-spec-3-reviews`.
- `proc-macro-warning` is licensed "GPL-3.0 OR Apache-2.0", and SpacetimeDSL takes it under Apache-2.0, which its own "MIT OR Apache-2.0" allows.

## Next

The spec on module unit testing, whose first round follows your answer.
