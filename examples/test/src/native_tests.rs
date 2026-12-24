//! Runs the runtime groups natively, through SpacetimeDB's `TestContext`, rather than on a
//! server: each group in a database of its own.

use {
    crate::{
        TEST_GROUPS, TestGroup,
        component::hook_test::my_procedure,
        entity::{EntityId, my_anonymous_view, my_view},
        environment_test::{CreateEnvironmentReading, DEPLOYMENT_REGION_IN_NATIVE_TESTS},
        spacetimedsl::{dsl, prelude::AsAnonymousViewContext, read_only_dsl},
    },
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
    let test_context = a_fresh_test_context();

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

/// A test datastore of its own, without any row, whose environment holds what a publish
/// supplies for the whole database: the deployment region that `environment_test` expects
/// natively, the [`crate::Env::TEST_RECEIVER_IDENTITY`] that `outbox_test` sends to, and the
/// [`crate::Env::RUN_FILE_STORAGE_TESTS`] that leaves the file calls out.
fn a_fresh_test_context() -> TestContext {
    let test_context = TestContext::new()
        .unwrap_or_else(|error| panic!("The test datastore should initialize! Got:\n{error}"));

    let environment = [
        (
            "DEPLOYMENT_REGION",
            DEPLOYMENT_REGION_IN_NATIVE_TESTS.to_string(),
        ),
        (
            "TEST_RECEIVER_IDENTITY",
            spacetimedb::Identity::ZERO.to_hex().to_string(),
        ),
        ("RUN_FILE_STORAGE_TESTS", "false".to_string()),
    ];

    for (key, value) in environment {
        test_context.set_env(key, value).unwrap_or_else(|error| {
            panic!("The test context should take {key}, which Env declares! Got:\n{error}")
        });
    }

    test_context
}

/// Creates an Entity in a transaction of its own, which commits it.
fn an_entity_committed_to(test_context: &TestContext) -> EntityId {
    test_context
        .with_reducer_tx(TestAuth::internal(), |ctx| {
            dsl(ctx).create_entity().map(|entity| entity.get_obj_id())
        })
        .unwrap_or_else(|error| panic!("Should create an Entity! Got:\n{error}"))
}

#[test]
fn a_procedure_commits_what_its_dsl_writes_inside_its_transaction() {
    let test_context = a_fresh_test_context();

    my_procedure(&mut test_context.procedure_context(TestAuth::internal()));

    let hook_calls = test_context
        .with_reducer_tx(TestAuth::internal(), |ctx| {
            Ok::<_, String>(dsl(ctx).count_of_all_hook_calls())
        })
        .unwrap_or_else(|error| panic!("Should count the hook calls! Got:\n{error}"));

    assert!(
        hook_calls > 0,
        "The hooks that my_procedure's DSL calls should have recorded their calls, which its transaction commits"
    );
}

#[test]
fn a_hook_in_a_procedures_transaction_reads_the_procedures_environment() {
    let test_context = a_fresh_test_context();

    let deployment_region = test_context
        .procedure_context(TestAuth::internal())
        .try_with_tx(|ctx| {
            dsl(ctx)
                .create_environment_reading(CreateEnvironmentReading {
                    deployment_region: None,
                })
                .map(|reading| reading.get_deployment_region().clone())
        })
        .unwrap_or_else(|error| panic!("Should create an EnvironmentReading! Got:\n{error}"));

    assert_eq!(
        deployment_region,
        Some(DEPLOYMENT_REGION_IN_NATIVE_TESTS.to_string()),
        "The before_insert hook should read the procedure's environment in its transaction"
    );
}

#[test]
fn a_view_context_of_the_test_context_reads_its_committed_rows() {
    let test_context = a_fresh_test_context();

    let entity_id = an_entity_committed_to(&test_context);

    let view_context = test_context.view_context(TestAuth::internal());

    read_only_dsl(&view_context)
        .get_entity_by_obj_id(entity_id)
        .unwrap_or_else(|error| panic!("The view context should find the Entity! Got:\n{error}"));
}

#[test]
fn an_anonymous_view_context_of_the_test_context_reads_its_committed_rows() {
    let test_context = a_fresh_test_context();

    let entity_id = an_entity_committed_to(&test_context);

    let anonymous_view_context = test_context.anonymous_view_context();

    read_only_dsl(&anonymous_view_context)
        .get_entity_by_obj_id(entity_id)
        .unwrap_or_else(|error| {
            panic!("The anonymous view context should find the Entity! Got:\n{error}")
        });
}

#[test]
fn the_anonymous_view_context_of_a_view_context_of_the_test_context_reads_its_committed_rows() {
    let test_context = a_fresh_test_context();

    let entity_id = an_entity_committed_to(&test_context);

    let anonymous_view_context = test_context
        .view_context(TestAuth::internal())
        .as_anonymous_view_context()
        .unwrap_or_else(|error| {
            panic!("A view context should convert to an anonymous one! Got:\n{error}")
        });

    read_only_dsl(&anonymous_view_context)
        .get_entity_by_obj_id(entity_id)
        .unwrap_or_else(|error| {
            panic!("The converted anonymous view context should find the Entity! Got:\n{error}")
        });
}

#[test]
fn the_views_of_entity_run_on_the_view_contexts_of_the_test_context() {
    let test_context = a_fresh_test_context();

    an_entity_committed_to(&test_context);

    assert!(
        my_view(&test_context.view_context(TestAuth::internal())).is_none(),
        "my_view should find no Entity with ID 0, since obj_id starts at 1"
    );

    assert!(
        my_anonymous_view(&test_context.anonymous_view_context()).is_empty(),
        "my_anonymous_view should find no Entity with ID 0, since obj_id starts at 1"
    );
}
