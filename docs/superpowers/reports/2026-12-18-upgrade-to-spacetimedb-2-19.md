# Issue 208, spec 1: upgrade, paired unique index and tiered storage, the report

**Table of Contents:**

- [Skipped changes](#skipped-changes)
- [What was built](#what-was-built)
- [What the review found](#what-the-review-found)
- [Rulings I made](#rulings-i-made)
- [Questions](#questions)
  - [1. `Index::name` renamed to `accessor`](#1-indexname-renamed-to-accessor)
  - [2. What the review found outside this range](#2-what-the-review-found-outside-this-range)
- [Environment](#environment)
- [Left in place](#left-in-place)
- [Next](#next)

**Answer Template:**

```md
# Everything

As you recommended.

Yes, but:

## 1. `Index::name` renamed to `accessor`

Yes, your recommended `a`, but

> TODO

TODO

## 2. What the review found outside this range

Yes, your recommended `a`, but

> TODO

TODO

---

TODO
```

## Skipped changes

None: nothing came up that only you could decide.

## What was built

On `upgrade-spacetimedb-to-2.19.0`, all committed, neither pushed nor in a pull request, since one pull request follows the last spec:

- `c947565`: `.tmp/` ignored.
- `1ea5390`: the design and the record of the run.
- `d2a6601`: SpacetimeDB and `spacetime-bindings-macro-input` 2.19.0, SpacetimeDSL 0.30.0. `cache_policy = ...` and canonical names `name = "..."` on tables and indices pass through `#[dsl]`, which refused them before.
- `912bd06`: [#174](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/174). A paired unique index is called through the method named after its column, and its DSL methods take that name. `Index::table_handle_method` holds it for crates building on `spacetimedsl_derive-input`.
- `1f7c9a7`: the fixes of the final review.

Gates on `1f7c9a7`:

- `./x.sh lint`: clean.
- `./x.sh unit-test`: 65 snapshot and contract tests, and every recorded diagnostic.
- `./x.sh test`: every runtime group, published to a local SpacetimeDB 2.19.0 server.

## What the review found

Three fresh reviewers, one per part of the 5,073 changed lines. No Critical finding.

- **Important, fixed:** `docs/DOCUMENTATION.md`'s installation snippet named `0.21.0`, stale since [#136](https://github.com/tamaro-skaljic/SpacetimeDSL/pull/136). It names `0.30.0` now.
- **Minor, all fixed in `1f7c9a7`:**
  - Tests: a snapshot of a direct index paired in `#[table]`, a referenced paired primary key in the snapshots, a soft deletion through a paired primary key in the runtime group, and `NotFoundError` pinned after each deletion.
  - Documentation: the note on index syntax, the wording of `cache_policy`, `unique_index(name = ...)` taking the accessor, and `docs/MIGRATION.md` linking the naming rule rather than repeating it.
  - Code and texts: `index_accessor` became `index_handle`, the cascade binds its index once, and comments that told history or linked the issue are gone. The runtime groups follow the repository's conventions, and the canonical names of the cache policy table differ from its plural name.
- **Left unread:** only `Cargo.lock`'s full text. Its whole diff was read and cross-checked against the registry.

## Rulings I made

- The runtime table with `cache_policy` and canonical names had its red watched through the snapshot fixture of the same table, not on the server.
  - A separately watched red of the runtime group, which would have failed at the same parse.
- Two warnings of markdownlint in `docs/DOCUMENTATION.md` fixed: a link fragment that no heading has, and `[timestamp]([TODO](url))`, now an ordinary link.
  - The `TODO` marker of the timestamp link, if it meant something.
- The `rustfmt` component added to the nightly toolchain, which rustup installed itself when `./x.sh format` first ran.
  - One component in `~/.rustup`, which `rustup component remove --toolchain nightly rustfmt` removes.
- `docs/MIGRATION.md` got a `markdownlint-configure-file` comment that sets MD024 to `siblings_only`, since each release's section repeats a sub-heading. markdownlint flagged that before this range too, not only from the third repetition on, as the ledger first said.
  - One lint setting in one file.
- The stale sections of `docs/DOCUMENTATION.md` that the review found outside this range stay as they are. Question 2 is about them.
  - Their readers meet them until a later change.

## Questions

### 1. `Index::name` renamed to `accessor`

SpacetimeDB 2.x calls an index's canonical name `name`, while `spacetimedsl_derive-input`'s `Index::name` holds the accessor, which is what the input crate calls `IndexArg::accessor`. 0.30.0 already breaks `Index` with its new field, so renaming the old one in the same release adds no second break. The design kept `name`.

- a. Rename it to `accessor` now, before 0.30.0, with its note in `docs/MIGRATION.md`.
- b. Keep `name`.

My recommendation: a.

`#[dsl(unique_index(name = ...))]` would keep its `name`: renaming it would break every module with a unique multi-column index.

### 2. What the review found outside this range

- `unique_index(name = "...")` with a string literal fails with syn's bare "expected identifier", without the list of accessors that an identifier gets.
- `unique_index(name = ...)` naming a single-column index or a hash index over several columns is accepted and does nothing.
- A non-unique `index(...)` over one column in `#[table]` gives methods named after its accessor, such as `get_shelved_books_by_by_shelf`, which the patterns of `docs/DOCUMENTATION.md` don't describe.
- `docs/DOCUMENTATION.md`'s "Generated Trait Names Reference" names traits that don't exist, since the DSL methods are inherent methods.

Each predates this range.

- a. I draft an issue for each, for you to file, and they wait for later.
- b. A small spec of its own fixes them within #208, before 0.30.0.
- c. Neither.

My recommendation: a.

The second one lets a mistake pass silently, but none of them comes from this upgrade, and #208 has five specs to go.

## Environment

Proposals for you to make on Windows, in the configuration repository:

- `nodejs` and `markdownlint-cli2` on the `PATH`: the hook of `SendUserFile` and the Markdown linter couldn't run, so I checked the Markdown by hand.
- `claude` on the `PATH`: the five-hour helper failed, so the run's wake-up fell back to 5 hours and 2 minutes.
- The `rustfmt` component of the nightly toolchain, for `./x.sh format`, declared where new containers get it, such as the project's devenv files.

Changed in this container: the `spacetime` CLI is 2.19.0, through `spacetime version upgrade`, and the nightly toolchain has `rustfmt`.

## Left in place

- The local SpacetimeDB server keeps running for the next specs.
- The spike's worktree, `.claude/worktrees/agent-a66d38c1832f5ef03` with 4.4 GB, stays for the spec on module unit testing.
- The design and the record stay in `docs/superpowers` until the branch is merged.
- The reviewers' reports and the run's ledger: `.tmp/issue-208-spec-1-reviews`.

## Next

The spec on module unit testing, whose first round follows your answers.
