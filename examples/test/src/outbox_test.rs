//! An outbox sends greetings to the receiver module through `send_greeting`, whose
//! `before(send)` hook sees each greeting first, and [`record_greeting_delivery`] records how the
//! receiver answered each one.
//!
//! Natively, nothing is delivered. On a server, `./x.sh test` publishes the receiver before the
//! test module, with its identity in `TEST_RECEIVER_IDENTITY` of [`crate::Env`], and after
//! `tester` it calls [`check_greeting_deliveries`] until both greetings of [`run_tests`] are
//! delivered.

use {
    crate::{EnvAccess, spacetimedsl::prelude::*, test_receiver},
    spacetimedb::Identity,
};

/// The text of the greeting that the receiver accepts, which `before_greeting_send` ends with an
/// exclamation mark.
const GREETING_TEXT: &str = "Hello";

/// What the receiver's `receive_greeting` answers an empty greeting with.
const REFUSAL_OF_AN_EMPTY_GREETING: &str = "A greeting needs a text!";

/// A greeting to the receiver module, which **SpacetimeDB** sends once the transaction commits.
#[spacetimedsl::dsl(
    plural_accessor = greetings,
    method(update = false, delete = false),
    hook(before(send))
)]
#[spacetimedb::table(accessor = greeting, outbox(test_receiver::receive_greeting))]
pub struct Greeting {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    receiver: test_receiver::Identity,

    text: String,
}

/// Ends each greeting that has a text with an exclamation mark, which the receiver then records.
#[spacetimedsl::hook]
fn before_greeting_send(
    _dsl: &DSL<'_, T>,
    mut send_request: SendGreeting,
) -> Result<SendGreeting, SpacetimeDSLError> {
    if !send_request.text.is_empty() {
        send_request.text.push('!');
    }

    Ok(send_request)
}

/// How the receiver answered a greeting.
#[derive(SpacetimeType, Clone, Debug, PartialEq)]
pub enum GreetingDeliveryOutcome {
    /// The receiver recorded the greeting.
    Accepted,

    /// The receiver refused the greeting, with the reason that it gave.
    Refused(String),
}

/// How the receiver answered a delivered greeting, which [`record_greeting_delivery`] records,
/// since **SpacetimeDB** deletes the greeting's row from the outbox once it has the answer.
#[spacetimedsl::dsl(
    plural_accessor = greeting_deliveries,
    method(update = false, delete = false)
)]
#[spacetimedb::table(accessor = greeting_delivery)]
pub struct GreetingDelivery {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    greeting_text: String,

    outcome: GreetingDeliveryOutcome,
}

/// Records how the receiver answered each delivered greeting, through the DSL, as any reducer
/// reaches it.
#[spacetimedb::reducer(on_result(greeting))]
pub fn record_greeting_delivery(
    ctx: &ReducerContext,
    greeting: Greeting,
    result: Result<(), String>,
) -> Result<(), String> {
    dsl(ctx).create_greeting_delivery(CreateGreetingDelivery {
        greeting_text: greeting.get_text().clone(),
        outcome: match result {
            Ok(()) => GreetingDeliveryOutcome::Accepted,
            Err(reason) => GreetingDeliveryOutcome::Refused(reason),
        },
    })?;

    Ok(())
}

/// Fails until **SpacetimeDB** has delivered both greetings of [`run_tests`]: the outbox is empty,
/// and [`record_greeting_delivery`] recorded that the receiver accepted the greeting with a text
/// and refused the empty one.
#[spacetimedb::reducer]
pub fn check_greeting_deliveries(ctx: &ReducerContext) -> Result<(), String> {
    let dsl = dsl(ctx);

    let pending_greetings = dsl.count_of_all_greetings();

    if pending_greetings > 0 {
        return Err(format!(
            "The outbox still holds greetings that await their delivery: {pending_greetings}!"
        ));
    }

    let recorded_deliveries = dsl
        .get_all_greeting_deliveries()
        .map(|delivery| {
            (
                delivery.get_greeting_text().clone(),
                delivery.get_outcome().clone(),
            )
        })
        .collect_vec();

    let expected_deliveries = [
        (
            format!("{GREETING_TEXT}!"),
            GreetingDeliveryOutcome::Accepted,
        ),
        (
            String::new(),
            GreetingDeliveryOutcome::Refused(REFUSAL_OF_AN_EMPTY_GREETING.to_string()),
        ),
    ];

    if recorded_deliveries.len() != expected_deliveries.len()
        || expected_deliveries
            .iter()
            .any(|expected_delivery| !recorded_deliveries.contains(expected_delivery))
    {
        return Err(format!(
            "The recorded deliveries should be {expected_deliveries:?}, in any order, but they're {recorded_deliveries:?}!"
        ));
    }

    Ok(())
}

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    a_greeting_is_sent_through_its_before_send_hook(dsl)?;

    a_greeting_that_the_receiver_refuses_is_sent_too(dsl)?;

    Ok(())
}

/// The receiver module, from the environment.
fn receiver<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<test_receiver::Identity, String> {
    let identity_in_hex = dsl.ctx().env().TEST_RECEIVER_IDENTITY();

    Identity::from_hex(&identity_in_hex)
        .map(test_receiver::Identity)
        .map_err(|error| {
            format!(
                "TEST_RECEIVER_IDENTITY should hold an identity in hex! It holds {identity_in_hex:?}: {error}"
            )
        })
}

fn a_greeting_is_sent_through_its_before_send_hook<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let greeting = dsl
        .send_greeting(SendGreeting {
            receiver: receiver(dsl)?,
            text: GREETING_TEXT.to_string(),
        })
        .map_err(|error| format!("Should send a greeting! Got:\n{error}"))?;

    let pending_greeting = dsl
        .get_greeting_by_id(greeting.get_id())
        .map_err(|error| format!("Should find the greeting until it's delivered! Got:\n{error}"))?;

    if *pending_greeting.get_text() != format!("{GREETING_TEXT}!") {
        return Err(format!(
            "The before_send hook should have ended the greeting with an exclamation mark, but it reads {:?}!",
            pending_greeting.get_text()
        ));
    }

    Ok(())
}

/// The receiver refuses an empty greeting, which the sender learns only once it's delivered.
fn a_greeting_that_the_receiver_refuses_is_sent_too<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    dsl.send_greeting(SendGreeting {
        receiver: receiver(dsl)?,
        text: String::new(),
    })
    .map_err(|error| format!("Should send an empty greeting! Got:\n{error}"))?;

    Ok(())
}
