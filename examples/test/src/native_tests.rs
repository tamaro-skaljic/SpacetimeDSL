//! Runs the runtime groups natively, through SpacetimeDB's `TestContext`, rather than on a
//! server: each group in a database of its own.

use {
    crate::{TEST_GROUPS, TestGroup, spacetimedsl::dsl},
    spacetimedb::test_utils::{TestAuth, TestContext},
};

/// Runs the group of `TEST_GROUPS` named `group_name` in a database of its own.
pub(crate) fn run_test_group(group_name: &str) {
    let (_, run_tests) = TEST_GROUPS
        .iter()
        .find(|(name, _)| *name == group_name)
        .unwrap_or_else(|| {
            panic!("TEST_GROUPS should hold {group_name}, which the declaration of its test names!")
        });

    run_in_a_database_of_its_own(group_name, *run_tests);
}

/// Runs `run_tests` as the reducer of an internal call, in a fresh test database, and fails
/// with the group's name and message where it returns an `Err`.
pub(crate) fn run_in_a_database_of_its_own(group_name: &str, run_tests: TestGroup) {
    let test_context = TestContext::new()
        .unwrap_or_else(|error| panic!("The test datastore should initialize! Got:\n{error}"));

    let result = test_context.with_reducer_tx(TestAuth::internal(), |ctx| run_tests(&dsl(ctx)));

    if let Err(message) = result {
        panic!("{group_name}: {message}");
    }
}

#[test]
#[should_panic(expected = "a_failing_group: the reason it gives")]
fn a_group_that_returns_an_err_fails_its_test_with_its_name_and_message() {
    run_in_a_database_of_its_own(
        "a_failing_group",
        |_| Err("the reason it gives".to_string()),
    );
}

#[test]
fn a_database_of_its_own_starts_without_the_rows_of_another() {
    run_in_a_database_of_its_own("creates_a_thing", |dsl| {
        dsl.create_crate_root_thing()?;

        Ok(())
    });

    run_in_a_database_of_its_own("counts_the_things", |dsl| {
        match dsl.count_of_all_crate_root_things() {
            0 => Ok(()),
            count => Err(format!(
                "A database of its own should hold no CrateRootThing of another test! It holds {count}."
            )),
        }
    });
}
