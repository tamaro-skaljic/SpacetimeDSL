//! Covers the arguments of `#[spacetimedb::table]` that `#[dsl]` passes on without reading them:
//! `cache_policy`, the table's canonical `name` and an index's canonical `name`.
//! `#[dsl(unique_index(name = ...))]` names that index by its accessor, not by its canonical name.

#[spacetimedsl::dsl(
    plural_name = archived_reports,
    method(update = true),
    unique_index(name = author_and_title),
)]
#[spacetimedb::table(
    accessor = archived_report,
    name = "archived_reports",
    cache_policy = required_on_disk,
    index(
        accessor = author_and_title,
        name = "archived_reports_by_author_and_title",
        btree(columns = [author, title]),
    ),
    public,
)]
pub struct ArchivedReport {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub author: String,

    pub title: String,
}
