//! A hook, and the view contexts that a reducer converts to, read the environment of their
//! context, which the module declares through `#[spacetimedb::env]`.
//!
//! The variable is optional, so a publish needs no value for it, and every read gives `None`
//! on a server. The native harness sets [`DEPLOYMENT_REGION_IN_NATIVE_TESTS`] for the database
//! of each group.

use crate::spacetimedsl::prelude::*;

/// The environment of the module, whose values each publish supplies.
#[spacetimedb::env]
pub struct Env {
    pub DEPLOYMENT_REGION: Option<String>,
}

/// The value of `DEPLOYMENT_REGION` that the native harness sets.
pub(crate) const DEPLOYMENT_REGION_IN_NATIVE_TESTS: &str = "eu-central-1";

/// A row that holds the deployment region that its `before(insert)` hook read from the
/// environment.
#[spacetimedsl::dsl(
    plural_accessor = environment_readings,
    method(update = false),
    hook(before(insert))
)]
#[spacetimedb::table(accessor = environment_reading)]
pub struct EnvironmentReading {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    deployment_region: Option<String>,
}

#[spacetimedsl::hook]
fn before_environment_reading_insert(
    dsl: &DSL<'_, T>,
    mut create_request: CreateEnvironmentReading,
) -> Result<CreateEnvironmentReading, SpacetimeDSLError> {
    create_request.deployment_region = dsl.ctx().env().DEPLOYMENT_REGION();

    Ok(create_request)
}

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    a_hook_reads_the_environment_of_its_context(dsl)?;

    the_view_contexts_of_a_reducer_read_its_environment(dsl)?;

    Ok(())
}

/// The deployment region that a read of the environment gives: none on a server, whose
/// publish supplies none, and the value of the native harness in a native test.
fn expected_deployment_region() -> Option<String> {
    if cfg!(target_arch = "wasm32") {
        None
    } else {
        Some(DEPLOYMENT_REGION_IN_NATIVE_TESTS.to_string())
    }
}

fn a_hook_reads_the_environment_of_its_context<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let reading = dsl
        .create_environment_reading(CreateEnvironmentReading {
            deployment_region: None,
        })
        .map_err(|error| format!("Should create an EnvironmentReading! Got:\n{error}"))?;

    if *reading.get_deployment_region() != expected_deployment_region() {
        return Err(format!(
            "The before_insert hook should have read the deployment region {:?} from the environment, but it stored {:?}!",
            expected_deployment_region(),
            reading.get_deployment_region()
        ));
    }

    Ok(())
}

/// Each conversion to a view context gives the view context the environment of the context
/// that it converts, as it gives the database.
fn the_view_contexts_of_a_reducer_read_its_environment<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let view_context = dsl.ctx().as_view_context()?;

    let deployment_regions = [
        ("view context", view_context.env().DEPLOYMENT_REGION()),
        (
            "anonymous view context",
            dsl.ctx()
                .as_anonymous_view_context()?
                .env()
                .DEPLOYMENT_REGION(),
        ),
        (
            "anonymous view context of the view context",
            view_context
                .as_anonymous_view_context()?
                .env()
                .DEPLOYMENT_REGION(),
        ),
    ];

    for (conversion, deployment_region) in deployment_regions {
        if deployment_region != expected_deployment_region() {
            return Err(format!(
                "The {conversion} of a reducer should read the deployment region {:?} from the reducer's environment, but it read {deployment_region:?}!",
                expected_deployment_region()
            ));
        }
    }

    Ok(())
}
