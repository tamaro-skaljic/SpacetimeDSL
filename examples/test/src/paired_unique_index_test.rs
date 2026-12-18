//! A `#[unique]` or `#[primary_key]` column paired with an index that `#[table]` declares on it
//! alone. SpacetimeDB makes the two one unique index, and names its method on the table handle
//! and on a view handle after the column, whatever the index's accessor, so the generated code
//! calls it by the column's name.
//!
//! The pairing lets a unique column choose its index algorithm, such as a hash index, which a
//! `#[unique]` alone doesn't, and a direct index exists only in such a pair.

use crate::spacetimedsl::prelude::*;

/// A reader of the newsletter. Its primary key is paired with a hash index, and its email with
/// a B-tree index.
#[spacetimedsl::dsl(plural_name = newsletter_subscribers, method(update = true, delete = true))]
#[spacetimedb::table(
    accessor = newsletter_subscriber,
    index(accessor = by_id, hash(columns = [id])),
    index(accessor = by_email, btree(columns = [email])),
    public,
)]
pub struct NewsletterSubscriber {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    #[referenced_by(path = self, table = newsletter_delivery)]
    id: u64,

    #[unique]
    email: String,

    pub display_name: String,
}

/// The pending delivery of the next issue to a subscriber, at most one per subscriber. Its
/// primary key is paired with a B-tree index, and so is its foreign key column, through which
/// the cascade of a deleted subscriber finds the delivery.
#[spacetimedsl::dsl(plural_name = newsletter_deliveries, method(update = false, delete = true))]
#[spacetimedb::table(
    accessor = newsletter_delivery,
    index(accessor = by_id, btree(columns = [id])),
    index(accessor = by_subscriber_id, btree(columns = [subscriber_id])),
    public,
)]
pub struct NewsletterDelivery {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    #[use_wrapper(NewsletterSubscriberId)]
    #[foreign_key(path = self, table = newsletter_subscriber, column = id, on_delete = Delete)]
    subscriber_id: u64,

    issue_number: u16,
}

/// An issue of the newsletter. Its number is paired with a direct index, which suits small
/// consecutive numbers.
#[spacetimedsl::dsl(plural_name = newsletter_issues, method(update = false, delete = true))]
#[spacetimedb::table(
    accessor = newsletter_issue,
    index(accessor = by_number, direct(column = [number])),
    public,
)]
pub struct NewsletterIssue {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    number: u16,

    title: String,
}

const EDITOR_EMAIL: &str = "editor@newsletter.example";

const READER_EMAIL: &str = "reader@newsletter.example";

/// The editor's own subscription, which a view reads through the read-only DSL on the paired
/// unique index of `email`.
#[spacetimedb::view(accessor = newsletter_editor, public)]
pub fn newsletter_editor(ctx: &AnonymousViewContext) -> Option<NewsletterSubscriber> {
    read_only_dsl(ctx)
        .get_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .ok()
}

pub fn run_tests(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let editor = subscriber_is_found_and_updated_through_paired_indices(dsl)?;

    view_reads_through_the_paired_index(dsl)?;

    issue_is_found_and_deleted_through_a_paired_direct_index(dsl)?;

    deleting_a_subscriber_through_its_email_cascades_into_its_delivery(dsl, &editor)?;

    subscriber_is_deleted_through_its_paired_primary_key(dsl)
}

/// Finds the editor through the paired email and the paired primary key, and renames them
/// through the paired primary key.
fn subscriber_is_found_and_updated_through_paired_indices(
    dsl: &DSL<'_, ReducerContext>,
) -> Result<NewsletterSubscriber, String> {
    let editor = dsl
        .create_newsletter_subscriber(CreateNewsletterSubscriber {
            email: EDITOR_EMAIL.to_string(),
            display_name: "Editor".to_string(),
        })
        .map_err(|e| format!("Should be able to subscribe the editor! Got:\n{e}"))?;

    let found_by_email = dsl
        .get_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .map_err(|e| format!("Should find the editor through the paired email! Got:\n{e}"))?;

    if found_by_email.get_id().ne(&editor.get_id()) {
        return Err(format!(
            "The paired email should find the editor {}, got: {}",
            editor.get_id(),
            found_by_email.get_id()
        ));
    }

    let mut renamed = dsl
        .get_newsletter_subscriber_by_id(editor.get_id())
        .map_err(|e| format!("Should find the editor through the paired primary key! Got:\n{e}"))?;

    renamed.set_display_name("Chief Editor".to_string());

    let updated = dsl
        .update_newsletter_subscriber_by_id(renamed)
        .map_err(|e| {
            format!("Should update the editor through the paired primary key! Got:\n{e}")
        })?;

    if updated.get_display_name().ne("Chief Editor") {
        return Err(format!(
            "The update should rename the editor to 'Chief Editor', got: {}",
            updated.get_display_name()
        ));
    }

    Ok(updated)
}

/// The view's read-only DSL finds the editor through the paired email on the view handle.
fn view_reads_through_the_paired_index(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let anonymous_view_context = dsl
        .ctx()
        .as_anonymous_view_context()
        .map_err(|e| format!("A reducer should give an anonymous view context! Got:\n{e}"))?;

    match newsletter_editor(&anonymous_view_context) {
        Some(editor) if editor.get_display_name() == "Chief Editor" => Ok(()),
        Some(editor) => Err(format!(
            "The view should see the renamed editor 'Chief Editor', got: {}",
            editor.get_display_name()
        )),
        None => Err("The view should find the editor through the paired email".to_string()),
    }
}

/// Finds an issue through its number, paired with a direct index, and deletes it through it.
fn issue_is_found_and_deleted_through_a_paired_direct_index(
    dsl: &DSL<'_, ReducerContext>,
) -> Result<(), String> {
    dsl.create_newsletter_issue(CreateNewsletterIssue {
        number: 1,
        title: "Welcome".to_string(),
    })
    .map_err(|e| format!("Should be able to publish the first issue! Got:\n{e}"))?;

    let issue = dsl
        .get_newsletter_issue_by_number(&1)
        .map_err(|e| format!("Should find the first issue through its paired number! Got:\n{e}"))?;

    if issue.get_title().ne("Welcome") {
        return Err(format!(
            "The first issue should be titled 'Welcome', got: {}",
            issue.get_title()
        ));
    }

    dsl.delete_newsletter_issue_by_number(&1).map_err(|e| {
        format!("Should delete the first issue through its paired number! Got:\n{e}")
    })?;

    dsl.get_newsletter_issue_by_number(&1)
        .err()
        .map(|_| ())
        .ok_or_else(|| "The first issue should be gone after its deletion".to_string())
}

/// Queues the editor's delivery, finds the editor from it through the wrapper's lookup, which
/// calls `get_newsletter_delivery_by_id`, and deletes the editor through the paired email, whose
/// cascade finds the delivery through its paired foreign key column.
fn deleting_a_subscriber_through_its_email_cascades_into_its_delivery(
    dsl: &DSL<'_, ReducerContext>,
    editor: &NewsletterSubscriber,
) -> Result<(), String> {
    let delivery = dsl
        .create_newsletter_delivery(CreateNewsletterDelivery {
            subscriber_id: editor.get_id(),
            issue_number: 2,
        })
        .map_err(|e| format!("Should be able to queue the editor's delivery! Got:\n{e}"))?;

    dsl.get_newsletter_delivery_by_subscriber_id(editor.get_id())
        .map_err(|e| {
            format!("Should find the delivery through its paired foreign key column! Got:\n{e}")
        })?;

    let subscriber_of_the_delivery = delivery
        .get_id()
        .get_newsletter_subscriber(dsl)
        .map_err(|e| format!("The delivery's wrapper should find its subscriber! Got:\n{e}"))?;

    if subscriber_of_the_delivery.get_id().ne(&editor.get_id()) {
        return Err(format!(
            "The delivery's subscriber should be the editor {}, got: {}",
            editor.get_id(),
            subscriber_of_the_delivery.get_id()
        ));
    }

    dsl.delete_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .map_err(|e| format!("Should delete the editor through the paired email! Got:\n{e}"))?;

    match dsl.get_newsletter_delivery_by_id(delivery.get_id()) {
        Err(SpacetimeDSLError::NotFoundError { .. }) => Ok(()),
        Err(other) => Err(format!(
            "The delivery should be gone with the editor, got another error:\n{other}"
        )),
        Ok(_) => Err("The cascade should delete the editor's delivery with the editor".to_string()),
    }
}

/// Deletes a reader through the paired primary key.
fn subscriber_is_deleted_through_its_paired_primary_key(
    dsl: &DSL<'_, ReducerContext>,
) -> Result<(), String> {
    let reader = dsl
        .create_newsletter_subscriber(CreateNewsletterSubscriber {
            email: READER_EMAIL.to_string(),
            display_name: "Reader".to_string(),
        })
        .map_err(|e| format!("Should be able to subscribe a reader! Got:\n{e}"))?;

    dsl.delete_newsletter_subscriber_by_id(reader.get_id())
        .map_err(|e| {
            format!("Should delete the reader through the paired primary key! Got:\n{e}")
        })?;

    match dsl.get_newsletter_subscriber_by_email(READER_EMAIL) {
        Err(SpacetimeDSLError::NotFoundError { .. }) => Ok(()),
        Err(other) => Err(format!(
            "The reader should be gone, got another error:\n{other}"
        )),
        Ok(_) => Err("The reader should be gone after the deletion".to_string()),
    }
}
