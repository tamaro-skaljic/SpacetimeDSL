//! A module's file columns and keys: a shared file, found by its download, whose comments go
//! with it, and an attachment, named by its file, with its download and the download of its
//! preview.
//!
//! Its rows hold made-up `FileRef`s, which need no file, so the group runs natively as on a
//! server.

use {
    crate::spacetimedsl::prelude::*,
    spacetimedb::{FileId, FileRef},
};

/// A file that the module shares through its download, which a `FileRef` grants.
#[spacetimedsl::dsl(plural_accessor = shared_files, method(update = true, delete = true))]
#[spacetimedb::table(accessor = shared_file)]
pub struct SharedFile {
    #[primary_key]
    #[create_wrapper]
    #[referenced_by(path = crate::file_storage_test, table = shared_file_comment)]
    download: FileRef,

    pub title: String,
}

/// A comment on a shared file, which goes with the shared file.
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
    #[foreign_key(
        path = crate::file_storage_test,
        table = shared_file,
        column = download,
        on_delete = Delete
    )]
    download: FileRef,

    text: String,
}

/// An attachment, named by its file, with its download and the download of its preview.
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

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    a_shared_file_is_found_by_its_download(dsl)?;

    a_comment_goes_with_its_shared_file(dsl)?;

    an_attachment_is_found_by_its_file_its_download_and_its_preview(dsl)?;

    Ok(())
}

fn a_shared_file_is_found_by_its_download<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    let shared_file = dsl
        .create_shared_file(CreateSharedFile {
            download: FileRef::new(FileId(1), 0x0011),
            title: "Minutes".to_string(),
        })
        .map_err(|error| format!("Should share a file! Got:\n{error}"))?;

    let found = dsl
        .get_shared_file_by_download(shared_file.get_download())
        .map_err(|error| format!("Should find the shared file by its download! Got:\n{error}"))?;

    if found.get_title() != "Minutes" {
        return Err(format!(
            "The shared file found by its download should be the one shared! Got:\n{found:?}"
        ));
    }

    Ok(())
}

fn a_comment_goes_with_its_shared_file<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    let shared_file = dsl
        .create_shared_file(CreateSharedFile {
            download: FileRef::new(FileId(2), 0x0022),
            title: "Agenda".to_string(),
        })
        .map_err(|error| format!("Should share a file! Got:\n{error}"))?;

    dsl.create_shared_file_comment(CreateSharedFileComment {
        download: shared_file.get_download().clone(),
        text: "See item 3".to_string(),
    })
    .map_err(|error| format!("Should comment on the shared file! Got:\n{error}"))?;

    dsl.delete_shared_file_by_download(shared_file.get_download())
        .map_err(|error| format!("Should delete the shared file! Got:\n{error}"))?;

    let comments_left = dsl
        .get_shared_file_comments_by_download(shared_file.get_download())
        .count();

    if comments_left != 0 {
        return Err(format!(
            "The comments of a deleted shared file should be deleted with it, but {comments_left} are left!"
        ));
    }

    Ok(())
}

fn an_attachment_is_found_by_its_file_its_download_and_its_preview<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let download = FileRef::new(FileId(3), 0x0033);

    let preview = FileRef::new(FileId(4), 0x0044);

    let attachment = dsl
        .create_attachment(CreateAttachment {
            file: FileId(3),
            download,
            preview,
        })
        .map_err(|error| format!("Should attach a file! Got:\n{error}"))?;

    dsl.get_attachment_by_file(attachment.get_file())
        .map_err(|error| format!("Should find the attachment by its file! Got:\n{error}"))?;

    dsl.get_attachment_by_download(&download)
        .map_err(|error| format!("Should find the attachment by its download! Got:\n{error}"))?;

    if dsl.get_attachments_by_preview(&preview).count() != 1 {
        return Err("Should find the attachment by the download of its preview!".to_string());
    }

    Ok(())
}
