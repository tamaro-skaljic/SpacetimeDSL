::spacetimedsl::spacetimedsl!();

use {
    crate::spacetimedsl::{DSL, Wrapper, dsl},
    log::info,
    spacetimedb::ReducerContext,
};

pub mod after_update_hook_test;
pub mod cache_policy_and_canonical_names_test;
pub mod cascade_hook_error_test;
pub mod component;
pub mod creation_default_test;
pub mod deletion_csv_test;
pub mod disallow_change_test;
pub mod disallow_soft_delete_and_cascade_test;
pub mod disallow_zero_test;
pub mod entity;
pub mod environment_test;
pub mod err_macro_test;
pub mod file_storage_test;
pub mod hand_written_wrapper_test;
pub mod hash_index_test;
pub mod hook_signature_test;
pub mod hook_trait_name_test;
pub mod mutual_reference_cascade_test;
#[cfg(test)]
mod native_tests;
pub mod outbox_test;
pub mod paired_unique_index_test;
pub mod primary_key_foreign_key_cascade_test;
pub mod reference_integrity_message_test;
pub mod referenced_row_method_opt_out_test;
pub mod referenced_row_method_test;
pub mod referenced_table_without_delete_methods_test;
pub mod self_referencing_cascade_test;
pub mod singleton_test;
pub mod singleton_with_default_test;
pub mod singleton_with_foreign_key_test;
pub mod soft_deletion;
pub mod string_reference_test;
pub mod table_level_index_foreign_key_test;
/// The bindings of the receiver module, `examples/test-receiver`, which `./x.sh bindings`
/// writes.
pub mod test_receiver;
pub mod timestamp_helper_test;
pub mod unique_constraint_message_test;
pub mod unique_hash_multi_column_index_test;
pub mod update_and_soft_delete_hook_test;

/// The environment of the module, whose values each publish supplies.
#[spacetimedb::env]
pub struct Env {
    /// What `environment_test` reads. Optional, so that a publish needs no value for it.
    pub DEPLOYMENT_REGION: Option<String>,

    /// The identity of the receiver module, in hex, which `outbox_test` sends to. `./x.sh test`
    /// publishes the receiver first and sets it at the publish of this module, while the native
    /// harness sets one that receives nothing.
    pub TEST_RECEIVER_IDENTITY: String,

    /// Whether `file_storage_test` creates, copies and deletes files, which a native build
    /// can't. The native harness sets `"false"`, and unset, as on a server, it means `"true"`.
    pub RUN_FILE_STORAGE_TESTS: Option<crate::file_storage_test::FileStorageTests>,
}

type TestGroup = fn(&DSL<'_, ReducerContext>) -> Result<(), String>;

/// Declares every group of runtime tests once, by a name and the function that runs it: in
/// `TEST_GROUPS`, which `tester` runs on a server, and as a native test of its own, which runs
/// the group in a database of its own.
macro_rules! test_groups {
    ($($group_name:ident => $run_tests:path),* $(,)?) => {
        /// Every group of runtime tests, in the order `tester` runs them. On a server, the groups
        /// share one database, so a count a group asserts has to be relative to a count taken
        /// before its act.
        const TEST_GROUPS: &[(&str, TestGroup)] = &[$((stringify!($group_name), $run_tests)),*];

        /// Each group of `TEST_GROUPS`, run natively in a database of its own.
        #[cfg(test)]
        mod every_runtime_group_passes_natively {
            $(
                #[test]
                fn $group_name() {
                    crate::native_tests::run_test_group(stringify!($group_name));
                }
            )*
        }
    };
}

test_groups! {
    crate_root_wrapper_test => crate_root_wrapper_test,
    entity => entity::run_tests,
    timestamp_helper_test => timestamp_helper_test::run_tests,
    component_identifier => component::identifier::run_tests,
    component_position => component::position::run_tests,
    component_test => component::test::run_tests,
    component_uuid_test => component::uuid_test::run_tests,
    component_uuid_reference_test => component::uuid_reference_test::run_tests,
    component_hook_test => component::hook_test::run_tests,
    singleton_test => singleton_test::run_tests,
    singleton_with_default_test => singleton_with_default_test::run_tests,
    singleton_with_foreign_key_test => singleton_with_foreign_key_test::run_tests,
    hand_written_wrapper_test => hand_written_wrapper_test::run_tests,
    hash_index_test => hash_index_test::run_tests,
    table_level_index_foreign_key_test => table_level_index_foreign_key_test::run_tests,
    hook_signature_test => hook_signature_test::run_tests,
    hook_trait_name_test => hook_trait_name_test::run_tests,
    primary_key_foreign_key_cascade_test => primary_key_foreign_key_cascade_test::run_tests,
    cascade_hook_error_test => cascade_hook_error_test::run_tests,
    soft_deletion => soft_deletion::run_tests,
    update_and_soft_delete_hook_test => update_and_soft_delete_hook_test::run_tests,
    self_referencing_cascade_test => self_referencing_cascade_test::run_tests,
    mutual_reference_cascade_test => mutual_reference_cascade_test::run_tests,
    reference_integrity_message_test => reference_integrity_message_test::run_tests,
    unique_constraint_message_test => unique_constraint_message_test::run_tests,
    referenced_table_without_delete_methods_test => referenced_table_without_delete_methods_test::run_tests,
    err_macro_test => err_macro_test::run_tests,
    creation_default_test => creation_default_test::run_tests,
    deletion_csv_test => deletion_csv_test::run_tests,
    disallow_zero_test => disallow_zero_test::run_tests,
    disallow_change_test => disallow_change_test::run_tests,
    disallow_soft_delete_and_cascade_test => disallow_soft_delete_and_cascade_test::run_tests,
    referenced_row_method_test => referenced_row_method_test::run_tests,
    referenced_row_method_opt_out_test => referenced_row_method_opt_out_test::run_tests,
    string_reference_test => string_reference_test::run_tests,
    after_update_hook_test => after_update_hook_test::run_tests,
    cache_policy_and_canonical_names_test => cache_policy_and_canonical_names_test::run_tests,
    paired_unique_index_test => paired_unique_index_test::run_tests,
    unique_hash_multi_column_index_test => unique_hash_multi_column_index_test::run_tests,
    environment_test => environment_test::run_tests,
    outbox_test => outbox_test::run_tests,
    file_storage_test => file_storage_test::run_tests,
}

/// Runs every test group, also after one of them failed, and fails with the messages of all
/// groups that failed. A group that panics still aborts the reducer, and with it every group
/// after it.
#[spacetimedb::reducer]
fn tester(ctx: &ReducerContext) -> Result<(), String> {
    let dsl = dsl(ctx);

    let failures: Vec<String> = TEST_GROUPS
        .iter()
        .filter_map(|(group_name, run_tests)| {
            info!("Running the {group_name} tests...");
            run_tests(&dsl)
                .err()
                .map(|message| format!("{group_name}: {message}"))
        })
        .collect();

    if !failures.is_empty() {
        return Err(format!(
            "{} test groups failed:\n{}",
            failures.len(),
            failures.join("\n")
        ));
    }

    info!("Test executed successfully!");
    Ok(())
}

/// A table declared at the crate root, next to `spacetimedsl!()`, where `spacetimedsl` names
/// both the runtime crate and the module that macro generates. Generated code has to reach the
/// runtime without naming it ambiguously.
#[::spacetimedsl::dsl(plural_accessor = crate_root_things, method(update = false))]
#[spacetimedb::table(accessor = crate_root_thing)]
pub struct CrateRootThing {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,
}

fn crate_root_wrapper_test(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let thing = dsl.create_crate_root_thing()?;

    let found_thing = dsl
        .get_crate_root_thing_by_id(CrateRootThingId::new(thing.get_id().value()))
        .map_err(|error| {
            format!("Should find a CrateRootThing by the value its wrapper holds! Got:\n{error}")
        })?;

    if found_thing.get_id().ne(&thing.get_id()) {
        return Err(
            "A CrateRootThingId built from the value of another should equal it!".to_string(),
        );
    }

    Ok(())
}
