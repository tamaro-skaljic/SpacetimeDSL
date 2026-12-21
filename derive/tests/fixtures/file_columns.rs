//! Covers file columns: a `FileRef` primary key, whose created wrapper has no `Default`, which
//! `FileRef` lacks, also where it's spelled `spacetimedb::FileRef` or
//! `spacetimedb::files::FileRef`; a foreign key to it,
//! which every value checks, since no `FileRef` references no row; and a `FileId` primary key,
//! whose wrapper keeps its `Default`, with a `#[unique]` and an indexed `FileRef`, which need no
//! wrapper.

use spacetimedb::{FileId, FileRef};

#[spacetimedsl::dsl(plural_accessor = shared_files, method(update = false, delete = true))]
#[spacetimedb::table(accessor = shared_file)]
pub struct SharedFile {
    #[primary_key]
    #[create_wrapper]
    #[referenced_by(path = self, table = shared_file_comment)]
    download: FileRef,
}

#[spacetimedsl::dsl(
    plural_accessor = shared_file_comments,
    method(update = false, delete = true)
)]
#[spacetimedb::table(accessor = shared_file_comment)]
pub struct SharedFileComment {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[index(btree)]
    #[use_wrapper(SharedFileDownload)]
    #[foreign_key(path = self, table = shared_file, column = download, on_delete = Delete)]
    download: FileRef,
}

#[spacetimedsl::dsl(plural_accessor = previews, method(update = false, delete = false))]
#[spacetimedb::table(accessor = preview)]
pub struct Preview {
    #[primary_key]
    #[create_wrapper]
    download: spacetimedb::files::FileRef,
}

#[spacetimedsl::dsl(plural_accessor = thumbnails, method(update = false, delete = false))]
#[spacetimedb::table(accessor = thumbnail)]
pub struct Thumbnail {
    #[primary_key]
    #[create_wrapper]
    download: spacetimedb::FileRef,
}

#[spacetimedsl::dsl(plural_accessor = attachments, method(update = false, delete = true))]
#[spacetimedb::table(accessor = attachment)]
pub struct Attachment {
    #[primary_key]
    #[create_wrapper]
    file: FileId,

    #[unique]
    download: FileRef,

    #[index(btree)]
    preview: FileRef,
}
