//! The arguments of `#[spacetimedb::table]` that `#[dsl]` passes on without reading them:
//! `cache_policy` and the canonical names of a table and of one of its indices.
//!
//! The snapshots in `spacetimedsl_derive` show that `#[dsl]` accepts them, but only a module
//! that is actually published proves that **SpacetimeDB** accepts such a table beside the code
//! that `#[dsl]` generates for it.

use crate::spacetimedsl::prelude::*;

/// A report that nobody changes once it's archived, and that is read too rarely to keep it in
/// memory.
#[spacetimedsl::dsl(
    plural_accessor = archived_reports,
    method(update = false),
    unique_index(accessor = author_and_title),
)]
#[spacetimedb::table(
    accessor = archived_report,
    name = "report_archive",
    cache_policy = required_on_disk,
    index(
        accessor = author_and_title,
        name = "report_archive_by_author_and_title",
        btree(columns = [author, title]),
    ),
    public,
)]
pub struct ArchivedReport {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    author: String,

    title: String,
}

const AUTHOR: &str = "Ada Lovelace";

const TITLE: &str = "Notes on the Analytical Engine";

/// Archives a report, finds it through its primary key and through the index with a canonical
/// name, and archives no second report of the same author and title, which
/// `unique_index(accessor = author_and_title)` forbids through the index's accessor.
pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    let archived_report = dsl
        .create_archived_report(CreateArchivedReport {
            author: AUTHOR.to_string(),
            title: TITLE.to_string(),
        })
        .map_err(|error| format!("Should be able to archive a report! Got:\n{error}"))?;

    let found_by_id = dsl
        .get_archived_report_by_id(archived_report.get_id())
        .map_err(|error| format!("Should find the archived report by its id! Got:\n{error}"))?;

    if found_by_id.get_title().ne(TITLE) {
        return Err(format!(
            "The archived report found by its id should carry the title '{TITLE}', got: {}",
            found_by_id.get_title()
        ));
    }

    dsl.get_archived_report_by_author_and_title(AUTHOR, TITLE)
        .map_err(|error| {
            format!(
                "Should find the archived report through the index with a canonical name! Got:\n{error}"
            )
        })?;

    match dsl.create_archived_report(CreateArchivedReport {
        author: AUTHOR.to_string(),
        title: TITLE.to_string(),
    }) {
        Err(SpacetimeDSLError::UniqueConstraintViolation { .. }) => Ok(()),
        Err(other) => Err(format!(
            "A second report of the same author and title should violate the unique multi-column index, got another error:\n{other}"
        )),
        Ok(_) => Err(
            "A second report of the same author and title should violate the unique multi-column index, but it was archived"
                .to_string(),
        ),
    }
}
