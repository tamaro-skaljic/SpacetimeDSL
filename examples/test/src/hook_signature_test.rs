//! The types in a hook's signature, which only compiles where the trait that
//! `#[spacetimedsl::dsl]` generates for it names the same ones.
//!
//! A hook takes and returns a row by its struct, also where the struct isn't the table's
//! accessor in PascalCase, as with an acronym.
//!
//! A before hook of an insert takes the request and returns it, also where the table asks for no
//! column, so that the hook can refuse the row.

use crate::spacetimedsl::prelude::*;

/// The VAT rate of a country.
#[spacetimedsl::dsl(
    plural_accessor = vat_rates,
    method(update = true, delete = true),
    hook(before(update, delete), after(insert, update))
)]
#[spacetimedb::table(accessor = vat_rate)]
pub struct VATRate {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub percent: u8,
}

#[spacetimedsl::hook]
fn after_vat_rate_insert(
    _dsl: &DSL<'_, T>,
    _new_vat_rate: &VATRate,
) -> Result<(), SpacetimeDSLError> {
    Ok(())
}

#[spacetimedsl::hook]
fn before_vat_rate_update(
    _dsl: &DSL<'_, T>,
    _old_vat_rate: &VATRate,
    mut new_vat_rate: VATRate,
) -> Result<VATRate, SpacetimeDSLError> {
    new_vat_rate.percent = new_vat_rate.percent.min(100);

    Ok(new_vat_rate)
}

#[spacetimedsl::hook]
fn after_vat_rate_update(
    _dsl: &DSL<'_, T>,
    _old_vat_rate: &VATRate,
    _new_vat_rate: &VATRate,
) -> Result<(), SpacetimeDSLError> {
    Ok(())
}

#[spacetimedsl::hook]
fn before_vat_rate_delete(
    _dsl: &DSL<'_, T>,
    _old_vat_rate: &VATRate,
) -> Result<(), SpacetimeDSLError> {
    Ok(())
}

/// The VAT settings of a shop, whose insert hook takes and returns the whole row, since a
/// singleton with a default has no `Create<Table>`.
#[spacetimedsl::dsl(singleton(with_default), method(update = true), hook(before(insert)))]
#[spacetimedb::table(accessor = vat_settings)]
pub struct VATSettings {
    pub prices_include_vat: bool,
}

impl DefaultSingleton for VATSettings {
    fn get_default(
        _dsl: &ReadOnlyDSL<'_, impl ReadContext>,
    ) -> Result<VATSettings, SpacetimeDSLError> {
        Ok(VATSettings {
            id: 0,
            prices_include_vat: true,
        })
    }
}

#[spacetimedsl::hook]
fn before_vat_settings_insert(
    _dsl: &DSL<'_, T>,
    new_vat_settings: VATSettings,
) -> Result<VATSettings, SpacetimeDSLError> {
    Ok(new_vat_settings)
}

/// A ticket of a shop's queue, whose number is its id, so that drawing one asks for nothing.
#[spacetimedsl::dsl(
    plural_accessor = queue_tickets,
    method(update = false, delete = true),
    hook(before(insert))
)]
#[spacetimedb::table(accessor = queue_ticket)]
pub struct QueueTicket {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,
}

#[spacetimedsl::hook]
fn before_queue_ticket_insert(
    dsl: &DSL<'_, T>,
    create_request: CreateQueueTicket,
) -> Result<CreateQueueTicket, SpacetimeDSLError> {
    if dsl.count_of_all_queue_tickets() > 0 {
        return err!("Somebody waits already!");
    }

    Ok(create_request)
}

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    a_hook_changes_a_row_whose_struct_is_named_otherwise(dsl)?;
    a_hook_refuses_a_row_whose_table_asks_for_no_column(dsl)
}

fn a_hook_changes_a_row_whose_struct_is_named_otherwise<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let mut vat_rate = dsl
        .create_vat_rate(CreateVatRate { percent: 19 })
        .map_err(|error| format!("Should create a VAT rate! Got:\n{error}"))?;

    vat_rate.set_percent(190);

    let vat_rate = dsl
        .update_vat_rate_by_id(vat_rate)
        .map_err(|error| format!("Should update the VAT rate! Got:\n{error}"))?;

    if *vat_rate.get_percent() != 100 {
        return Err(format!(
            "The before_update hook should cap the VAT rate at 100 percent! Got:\n{vat_rate:?}"
        ));
    }

    Ok(())
}

fn a_hook_refuses_a_row_whose_table_asks_for_no_column<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let queue_ticket = dsl
        .create_queue_ticket(CreateQueueTicket {})
        .map_err(|error| format!("Should draw the first ticket! Got:\n{error}"))?;

    if let Ok(second_queue_ticket) = dsl.create_queue_ticket(CreateQueueTicket {}) {
        return Err(format!(
            "The before_insert hook should refuse a second ticket! Got:\n{second_queue_ticket:?}"
        ));
    }

    dsl.delete_queue_ticket_by_id(queue_ticket.get_id())
        .map_err(|error| format!("Should serve the first ticket! Got:\n{error}"))?;

    Ok(())
}
