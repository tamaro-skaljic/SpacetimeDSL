//! An outbox sends greetings to the receiver module through `send_greeting`, whose
//! `before(send)` hook sees each greeting first.
//!
//! Natively, nothing is delivered. On a server, `./x.sh test` publishes the receiver before the
//! test module, with its identity in `TEST_RECEIVER_IDENTITY` of [`crate::Env`].

use {
    crate::{EnvAccess, spacetimedsl::prelude::*, test_receiver},
    spacetimedb::Identity,
};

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
            text: "Hello".to_string(),
        })
        .map_err(|error| format!("Should send a greeting! Got:\n{error}"))?;

    let pending_greeting = dsl
        .get_greeting_by_id(greeting.get_id())
        .map_err(|error| format!("Should find the greeting until it's delivered! Got:\n{error}"))?;

    if pending_greeting.get_text() != "Hello!" {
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
