# Getters and setters: report

**Table of Contents:**

- [Questions](#questions)
  - [1. The complete example's reference docs](#1-the-complete-examples-reference-docs)
- [What was built](#what-was-built)
- [Checks](#checks)
- [Review](#review)
- [Next](#next)

**Answer Template:**

```md
# Everything

As you recommended.

Yes, but:

## 1. The complete example's reference docs

Yes, your recommended `a`, but

> TODO

TODO

---

TODO
```

## Questions

### 1. The complete example's reference docs

The run left two files of the complete example unchanged, since no spec of #208 touched them:

- `examples/complete/docs/spacetimedsl/Summary.md`, the feature reference that the complete example's architect covers: `plural_name` 23 times, `unique_index(name = ...)` 7 times, and "accessor" for getters and setters at lines 5 and 874, and for the context traits at line 35.
- `examples/complete/docs/spacetimedsl/SpacetimeDSL-to-delete.md`, which nothing links: `plural_name` 13 times, `unique_index(name = ...)` 5 times, and "Accessor Methods" at line 421.

Spec 2 deprecated both keys, so an architect that follows these files writes code that warns, and fails a build that denies warnings.

- a) A small step on this branch before the next spec: `Summary.md` takes `plural_accessor`, `unique_index(accessor = ...)` and this spec's words, and `SpacetimeDSL-to-delete.md` goes.
- b) As `a`, but `SpacetimeDSL-to-delete.md` stays and changes as `Summary.md` does.
- c) Both stay as they are until the complete example gets built.

My recommendation: a.

## What was built

One commit, `92a0485`, after the record's `d49ffd0`:

- **Documentation:** the heading "Getters and Setters", which `README.md`'s "🔄 Automatic Getters and Setters" links; the feature list's "Automatic getters and setters"; and the prelude list's "traits for the parts of a context", which called the context traits accessor traits.
- **Code:** `spacetimedsl_derive`'s private `output::getter_or_setter`, with `GetterOrSetter` and `GetterOrSetterDefinition`, and the doc comments that meant getters and setters, in both derive crates, a compile test and a fixture.
- **Tests:** the fixture `restricted_setter_and_mut_getter_visibility`, whose 8 snapshots moved unchanged.
- **Unchanged:** the generated code, and `docs/MIGRATION.md`, since nothing public changes.

## Checks

The full gate on `92a0485`:

- `./x.sh format`: unchanged on a second run.
- `./x.sh lint`: clean.
- `./x.sh unit-test`: 69/69, and the compile tests.
- `./x.sh test`: "Test executed successfully!".

## Review

A self-review of the 81 changed lines, against the spec and the record's review focus, found nothing to fix:

- No link to `#accessor-methods-getterssetters` is left.
- No "accessor" for a column's methods is left in the documentation, `README.md` or the code, apart from question 1's files.
- The renamed fixture is registered under its own name.

The run's other rulings are all wordings, which the diff shows, and stand in the ledger's copy at `.tmp/issue-208-getters-and-setters/progress.md`.

## Next

The spec on module unit testing, #209, whose brainstorming starts once you've answered.
