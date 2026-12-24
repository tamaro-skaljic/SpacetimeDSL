//! A `#[unique]` or `#[primary_key]` column paired with an index that `#[table]` declares on it
//! alone. SpacetimeDB makes the two one unique index, and names its method on the table handle
//! and on a view handle after the column, whatever the index's accessor, so the generated code
//! calls it by the column's name.
//!
//! The pairing is one way for a unique column to choose its index algorithm, such as a hash
//! index, which `#[unique]` alone doesn't, and SpacetimeDB requires a `#[unique]` or
//! `#[primary_key]` beside every direct index.

use crate::spacetimedsl::prelude::*;

/// A reader of the newsletter. Its primary key is paired with a hash index, and its email with
/// a B-tree index.
#[spacetimedsl::dsl(plural_accessor = newsletter_subscribers, method(update = true, delete = true))]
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

/// The pending delivery of the next issue to a subscriber, at most one per subscriber, which is
/// retired when it's cancelled. Its primary key is paired with a B-tree index, and so is its
/// foreign key column, through which the cascade of a deleted subscriber finds the delivery.
#[spacetimedsl::dsl(
    plural_accessor = newsletter_deliveries,
    method(update = false, delete = true, soft_delete = true),
)]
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

    deleted: bool,
}

/// An issue of the newsletter. Its number is paired with a direct index, which suits small
/// consecutive numbers.
#[spacetimedsl::dsl(plural_accessor = newsletter_issues, method(update = false, delete = true))]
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

const EDITOR_DISPLAY_NAME: &str = "Editor";

const RENAMED_EDITOR_DISPLAY_NAME: &str = "Chief Editor";

const READER_DISPLAY_NAME: &str = "Reader";

const FIRST_ISSUE_NUMBER: u16 = 1;

const FIRST_ISSUE_TITLE: &str = "Welcome";

const SECOND_ISSUE_NUMBER: u16 = 2;

/// The editor's own subscription, which a view reads through the read-only DSL on the paired
/// unique index of `email`.
#[spacetimedb::view(accessor = newsletter_editor, public)]
pub fn newsletter_editor(ctx: &AnonymousViewContext) -> Option<NewsletterSubscriber> {
    read_only_dsl(ctx)
        .get_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .ok()
}

pub(crate) fn run_tests(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let editor = subscriber_is_found_and_updated_through_paired_indices(dsl)?;

    view_reads_through_the_paired_index(dsl)?;

    issue_is_found_and_deleted_through_a_paired_direct_index(dsl)?;

    delivery_is_cancelled_through_its_paired_primary_key(dsl, &editor)?;

    deleting_a_subscriber_through_its_email_cascades_into_its_delivery(dsl, &editor)?;

    subscriber_is_deleted_through_its_paired_primary_key(dsl)
}

/// Finds the editor through the paired email and the paired primary key, renames them through
/// the paired primary key, and finds the new name through the paired email.
fn subscriber_is_found_and_updated_through_paired_indices(
    dsl: &DSL<'_, ReducerContext>,
) -> Result<NewsletterSubscriber, String> {
    let editor = dsl
        .create_newsletter_subscriber(CreateNewsletterSubscriber {
            email: EDITOR_EMAIL.to_string(),
            display_name: EDITOR_DISPLAY_NAME.to_string(),
        })
        .map_err(|error| format!("Should be able to subscribe the editor! Got:\n{error}"))?;

    let found_by_email = dsl
        .get_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .map_err(|error| {
            format!("Should find the editor through the paired email! Got:\n{error}")
        })?;

    if found_by_email.get_id().ne(&editor.get_id()) {
        return Err(format!(
            "The paired email should find the editor {}, got: {}",
            editor.get_id(),
            found_by_email.get_id()
        ));
    }

    let mut editor_to_rename = dsl
        .get_newsletter_subscriber_by_id(editor.get_id())
        .map_err(|error| {
            format!("Should find the editor through the paired primary key! Got:\n{error}")
        })?;

    editor_to_rename.set_display_name(RENAMED_EDITOR_DISPLAY_NAME.to_string());

    dsl.update_newsletter_subscriber_by_id(editor_to_rename)
        .map_err(|error| {
            format!("Should update the editor through the paired primary key! Got:\n{error}")
        })?;

    let renamed_editor = dsl
        .get_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .map_err(|error| {
            format!("Should find the renamed editor through the paired email! Got:\n{error}")
        })?;

    if renamed_editor
        .get_display_name()
        .ne(RENAMED_EDITOR_DISPLAY_NAME)
    {
        return Err(format!(
            "The update should rename the editor to '{RENAMED_EDITOR_DISPLAY_NAME}', got: {}",
            renamed_editor.get_display_name()
        ));
    }

    Ok(renamed_editor)
}

/// The view's read-only DSL finds the renamed editor through the paired email on the view
/// handle.
fn view_reads_through_the_paired_index(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let anonymous_view_context = dsl.ctx().as_anonymous_view_context().map_err(|error| {
        format!("A reducer should give an anonymous view context! Got:\n{error}")
    })?;

    match newsletter_editor(&anonymous_view_context) {
        Some(editor) if editor.get_display_name() == RENAMED_EDITOR_DISPLAY_NAME => Ok(()),
        Some(editor) => Err(format!(
            "The view should see the renamed editor '{RENAMED_EDITOR_DISPLAY_NAME}', got: {}",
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
        number: FIRST_ISSUE_NUMBER,
        title: FIRST_ISSUE_TITLE.to_string(),
    })
    .map_err(|error| format!("Should be able to publish the first issue! Got:\n{error}"))?;

    let issue = dsl
        .get_newsletter_issue_by_number(&FIRST_ISSUE_NUMBER)
        .map_err(|error| {
            format!("Should find the first issue through its paired number! Got:\n{error}")
        })?;

    if issue.get_title().ne(FIRST_ISSUE_TITLE) {
        return Err(format!(
            "The first issue should be titled '{FIRST_ISSUE_TITLE}', got: {}",
            issue.get_title()
        ));
    }

    dsl.delete_newsletter_issue_by_number(&FIRST_ISSUE_NUMBER)
        .map_err(|error| {
            format!("Should delete the first issue through its paired number! Got:\n{error}")
        })?;

    match dsl.get_newsletter_issue_by_number(&FIRST_ISSUE_NUMBER) {
        Err(SpacetimeDSLError::NotFoundError { .. }) => Ok(()),
        Err(other) => Err(format!(
            "The first issue should be gone, got another error:\n{other}"
        )),
        Ok(_) => Err("The first issue should be gone after its deletion".to_string()),
    }
}

/// Queues the editor's delivery, finds it through its paired foreign key column, finds the
/// editor from it through the wrapper's lookup, which calls `get_newsletter_delivery_by_id`,
/// and cancels it through its paired primary key, which retires it.
fn delivery_is_cancelled_through_its_paired_primary_key(
    dsl: &DSL<'_, ReducerContext>,
    editor: &NewsletterSubscriber,
) -> Result<(), String> {
    let delivery = dsl
        .create_newsletter_delivery(CreateNewsletterDelivery {
            subscriber_id: editor.get_id(),
            issue_number: SECOND_ISSUE_NUMBER,
        })
        .map_err(|error| format!("Should be able to queue the editor's delivery! Got:\n{error}"))?;

    dsl.get_newsletter_delivery_by_subscriber_id(editor.get_id())
        .map_err(|error| {
            format!("Should find the delivery through its paired foreign key column! Got:\n{error}")
        })?;

    let subscriber_of_the_delivery =
        delivery
            .get_id()
            .get_newsletter_subscriber(dsl)
            .map_err(|error| {
                format!("The delivery's wrapper should find its subscriber! Got:\n{error}")
            })?;

    if subscriber_of_the_delivery.get_id().ne(&editor.get_id()) {
        return Err(format!(
            "The delivery's subscriber should be the editor {}, got: {}",
            editor.get_id(),
            subscriber_of_the_delivery.get_id()
        ));
    }

    dsl.soft_delete_newsletter_delivery_by_id(delivery.get_id())
        .map_err(|error| {
            format!("Should cancel the delivery through its paired primary key! Got:\n{error}")
        })?;

    let cancelled_delivery = dsl
        .get_newsletter_delivery_by_id(delivery.get_id())
        .map_err(|error| {
            format!("The cancelled delivery should stay in its table! Got:\n{error}")
        })?;

    match *cancelled_delivery.get_deleted() {
        true => Ok(()),
        false => Err("The cancelled delivery should be marked as deleted".to_string()),
    }
}

/// Deletes the editor through the paired email, whose cascade finds the editor's cancelled
/// delivery through its paired foreign key column and deletes it.
fn deleting_a_subscriber_through_its_email_cascades_into_its_delivery(
    dsl: &DSL<'_, ReducerContext>,
    editor: &NewsletterSubscriber,
) -> Result<(), String> {
    dsl.delete_newsletter_subscriber_by_email(EDITOR_EMAIL)
        .map_err(|error| {
            format!("Should delete the editor through the paired email! Got:\n{error}")
        })?;

    match dsl.get_newsletter_delivery_by_subscriber_id(editor.get_id()) {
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
            display_name: READER_DISPLAY_NAME.to_string(),
        })
        .map_err(|error| format!("Should be able to subscribe a reader! Got:\n{error}"))?;

    dsl.delete_newsletter_subscriber_by_id(reader.get_id())
        .map_err(|error| {
            format!("Should delete the reader through the paired primary key! Got:\n{error}")
        })?;

    match dsl.get_newsletter_subscriber_by_email(READER_EMAIL) {
        Err(SpacetimeDSLError::NotFoundError { .. }) => Ok(()),
        Err(other) => Err(format!(
            "The reader should be gone, got another error:\n{other}"
        )),
        Ok(_) => Err("The reader should be gone after the deletion".to_string()),
    }
}
