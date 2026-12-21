//! An outbox sends greetings to the receiver module through `send_greeting`, whose
//! `before(send)` hook sees each greeting first, and [`record_greeting_delivery`] records how the
//! receiver answered each one.
//!
//! The receiver is [`crate::Env::TEST_RECEIVER_IDENTITY`]. On a server, after `tester`, `./x.sh
//! test` calls [`check_greeting_deliveries`] until the greetings of [`run_tests`] are delivered.

use {
    crate::{EnvAccess, spacetimedsl::prelude::*, test_receiver},
    spacetimedb::Identity,
};

/// The text of the greeting that the receiver accepts, before [`hooked_greeting_text`]. `./x.sh
/// test` looks for the hooked text, `"Hello!"`, in the receiver's `received_greeting`.
const GREETING_TEXT: &str = "Hello";

/// What the receiver's `receive_greeting` answers an empty greeting with.
const REFUSAL_OF_AN_EMPTY_GREETING: &str = "A greeting needs a text!";

/// The most characters that `before_greeting_send` lets a greeting have.
const LONGEST_GREETING: usize = 280;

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

/// The text of [`GREETING_TEXT`] once `before_greeting_send` ended it with an exclamation mark.
fn hooked_greeting_text() -> String {
    format!("{GREETING_TEXT}!")
}

/// Refuses a greeting longer than [`LONGEST_GREETING`], and ends each greeting that has a text
/// with an exclamation mark, which the receiver then records.
#[spacetimedsl::hook]
fn before_greeting_send(
    _dsl: &DSL<'_, T>,
    mut send_request: SendGreeting,
) -> Result<SendGreeting, SpacetimeDSLError> {
    if send_request.text.chars().count() > LONGEST_GREETING {
        return err!("A greeting has at most {LONGEST_GREETING} characters!");
    }

    if !send_request.text.is_empty() {
        send_request.text.push('!');
    }

    Ok(send_request)
}

/// A greeting to the receiver module that the outbox holds once per text, until it's delivered.
#[spacetimedsl::dsl(
    plural_accessor = one_time_greetings,
    method(update = false, delete = false)
)]
#[spacetimedb::table(accessor = one_time_greeting, outbox(test_receiver::receive_greeting))]
pub struct OneTimeGreeting {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    receiver: test_receiver::Identity,

    #[unique]
    text: String,
}

/// A request to the receiver module to ship one line of an order, which the outbox holds once per
/// order line, until it's delivered.
#[spacetimedsl::dsl(
    plural_accessor = shipment_requests,
    method(update = false, delete = false),
    unique_index(accessor = order_and_line)
)]
#[spacetimedb::table(
    accessor = shipment_request,
    outbox(test_receiver::request_shipment),
    index(accessor = order_and_line, btree(columns = [order_id, line]))
)]
pub struct ShipmentRequest {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    warehouse: test_receiver::Identity,

    #[disallow(zero)]
    order_id: u64,

    #[param(name = line_number)]
    line: u32,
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

/// Fails until **SpacetimeDB** has delivered the greetings of [`run_tests`]: the outbox is empty,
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
        (hooked_greeting_text(), GreetingDeliveryOutcome::Accepted),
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

    a_greeting_that_its_before_send_hook_refuses_stays_out_of_the_outbox(dsl)?;

    a_second_one_time_greeting_with_the_same_text_is_refused_with_send(dsl)?;

    a_shipment_request_for_no_order_is_refused_with_send(dsl)?;

    a_second_shipment_request_for_the_same_order_line_is_refused_with_send(dsl)?;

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

    if *pending_greeting.get_text() != hooked_greeting_text() {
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

/// A greeting longer than [`LONGEST_GREETING`], which `before_greeting_send` refuses, stays out of
/// the outbox, so nothing is sent.
fn a_greeting_that_its_before_send_hook_refuses_stays_out_of_the_outbox<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let pending_greetings_before = dsl.count_of_all_greetings();

    let result = dsl.send_greeting(SendGreeting {
        receiver: receiver(dsl)?,
        text: "a".repeat(LONGEST_GREETING + 1),
    });

    let expected_message = format!("A greeting has at most {LONGEST_GREETING} characters!");

    match result {
        Err(SpacetimeDSLError::Error(message)) if message == expected_message => {}
        other => {
            return Err(format!(
                "The before_send hook should refuse a greeting longer than {LONGEST_GREETING} characters with {expected_message:?}! Got:\n{other:?}"
            ));
        }
    }

    let pending_greetings_after = dsl.count_of_all_greetings();

    if pending_greetings_after != pending_greetings_before {
        return Err(format!(
            "A greeting that the before_send hook refused should stay out of the outbox, which holds {pending_greetings_after} greetings instead of {pending_greetings_before}!"
        ));
    }

    Ok(())
}

/// A second greeting with the text of a pending one breaks the unique constraint of the
/// `one_time_greeting` outbox, whose error says send, as `send_one_time_greeting` does.
fn a_second_one_time_greeting_with_the_same_text_is_refused_with_send<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let welcome = || -> Result<SendOneTimeGreeting, String> {
        Ok(SendOneTimeGreeting {
            receiver: receiver(dsl)?,
            text: "Welcome".to_string(),
        })
    };

    dsl.send_one_time_greeting(welcome()?)
        .map_err(|error| format!("Should send a one-time greeting! Got:\n{error}"))?;

    let error = match dsl.send_one_time_greeting(welcome()?) {
        Ok(greeting) => {
            return Err(format!(
                "Sending a second one-time greeting with the same text should fail! Got:\n{greeting:?}"
            ));
        }
        Err(error) => error,
    };

    let expected_start = "Unique Constraint Violation Error while trying to send a row through the `one_time_greeting` table!";

    if !error.to_string().starts_with(expected_start) {
        return Err(format!(
            "A unique-constraint violation of send_one_time_greeting should say send!\n\nExpected the start:\n{expected_start}\n\nActual:\n{error}"
        ));
    }

    Ok(())
}

/// A shipment request for no order, which `#[disallow(zero)]` refuses on the outbox, is refused
/// with a message that says send.
fn a_shipment_request_for_no_order_is_refused_with_send<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let result = dsl.send_shipment_request(SendShipmentRequest {
        warehouse: receiver(dsl)?,
        order_id: 0,
        line: 1,
    });

    let expected = "Disallowed Value Error while trying to send a row through the `shipment_request` table because `order_id` is `0`, which `#[disallow(zero)]` forbids!";

    match result {
        Err(error) if error.to_string() == expected => Ok(()),
        other => Err(format!(
            "A shipment request for no order should be refused with a message that says send!\n\nExpected:\n{expected}\n\nActual:\n{other:?}"
        )),
    }
}

/// A second shipment request for the same order line breaks the unique multi-column index of the
/// outbox, whose check SpacetimeDSL runs on `send_shipment_request` as on a create, and whose
/// error says send.
fn a_second_shipment_request_for_the_same_order_line_is_refused_with_send<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let first_line_of_the_first_order = || -> Result<SendShipmentRequest, String> {
        Ok(SendShipmentRequest {
            warehouse: receiver(dsl)?,
            order_id: 1,
            line: 1,
        })
    };

    dsl.send_shipment_request(first_line_of_the_first_order()?)
        .map_err(|error| format!("Should send a shipment request! Got:\n{error}"))?;

    let error = match dsl.send_shipment_request(first_line_of_the_first_order()?) {
        Ok(request) => {
            return Err(format!(
                "Sending a second shipment request for the same order line should fail! Got:\n{request:?}"
            ));
        }
        Err(error) => error,
    };

    let expected_start = "Unique Constraint Violation Error while trying to send a row through the `shipment_request` table";

    if !error.to_string().starts_with(expected_start) {
        return Err(format!(
            "The unique multi-column index of the shipment_request outbox should refuse a second request for the same order line with a message that says send!\n\nExpected the start:\n{expected_start}\n\nActual:\n{error}"
        ));
    }

    Ok(())
}
