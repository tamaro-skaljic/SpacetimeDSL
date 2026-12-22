//! A module's file columns and keys: a shared file, found by its download, whose comments go
//! with it, and an attachment, named by its file, with its download and the download of its
//! preview.
//!
//! Its rows hold made-up `FileRef`s, which need no file, so the group runs natively as on a
//! server. The messages that name a `FileRef` show it without its read secret, also where it's
//! spelled through an alias, or wrapped by hand. Its file calls, through a hook too, run where
//! [`crate::Env::RUN_FILE_STORAGE_TESTS`] lets them.
//!
//! The module creates its own files, since uploads and deletions come over HTTP, which the
//! `spacetime` CLI can't send, and a native check that a call of the files fails would test only
//! **SpacetimeDB**'s stubs.

use {
    crate::{EnvAccess, spacetimedsl::prelude::*},
    spacetimedb::{FileId, FileRef},
    std::fmt,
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

/// The download of a mirror, spelled through an alias of `FileRef`.
pub type MirrorDownload = spacetimedb::FileRef;

/// A mirror of a shared file, whose download is spelled through an alias.
#[spacetimedsl::dsl(plural_accessor = mirrors, method(update = false, delete = true))]
#[spacetimedb::table(accessor = mirror)]
pub struct Mirror {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    download: MirrorDownload,
}

/// A bookmark of a page of a file, once per download and page.
#[spacetimedsl::dsl(
    plural_accessor = bookmarks,
    method(update = false, delete = true),
    unique_index(accessor = download_and_page)
)]
#[spacetimedb::table(
    accessor = bookmark,
    index(accessor = download_and_page, btree(columns = [download, page]))
)]
pub struct Bookmark {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    download: FileRef,

    page: u32,
}

/// The download of an archive, wrapped by hand, whose `Display` prints the download as a URL
/// does, read secret included.
#[derive(SpacetimeType, Clone, Debug, PartialEq, PartialOrd)]
pub struct FileArchiveDownload {
    download: FileRef,
}

impl Wrapper<FileRef> for FileArchiveDownload {
    fn new(download: FileRef) -> FileArchiveDownload {
        FileArchiveDownload { download }
    }

    fn value(&self) -> FileRef {
        self.download
    }
}

impl fmt::Display for FileArchiveDownload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.download)
    }
}

/// An archive of a file, named by its download, which a hand-written wrapper wraps.
#[spacetimedsl::dsl(plural_accessor = file_archives, method(update = false, delete = true))]
#[spacetimedb::table(accessor = file_archive)]
pub struct FileArchive {
    #[primary_key]
    #[use_wrapper(FileArchiveDownload)]
    download: FileRef,
}

/// The values of [`crate::Env::RUN_FILE_STORAGE_TESTS`].
#[derive(spacetimedb::EnvironmentValue, Debug, PartialEq)]
pub enum FileStorageTests {
    #[env(value = "true")]
    Run,

    #[env(value = "false")]
    Skip,
}

/// A file that the module stored, with its download.
#[spacetimedsl::dsl(
    plural_accessor = stored_files,
    method(update = false, delete = true),
    hook(before(insert))
)]
#[spacetimedb::table(accessor = stored_file)]
pub struct StoredFile {
    #[primary_key]
    #[create_wrapper]
    file: FileId,

    #[unique]
    download: FileRef,
}

/// The refusal of a stored file whose file doesn't exist.
const NO_SUCH_FILE: &str = "A stored file needs a file that exists, with its download!";

/// Refuses to store a file that doesn't exist, or a download that isn't its, which it asks the
/// module's files.
#[spacetimedsl::hook]
fn before_stored_file_insert(
    dsl: &DSL<'_, T>,
    create_stored_file_request: CreateStoredFile,
) -> Result<CreateStoredFile, SpacetimeDSLError> {
    if dsl.ctx().files().reference(create_stored_file_request.file)
        != Some(create_stored_file_request.download)
    {
        return err!(NO_SUCH_FILE);
    }

    Ok(create_stored_file_request)
}

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    a_shared_file_is_found_by_its_download(dsl)?;

    a_comment_goes_with_its_shared_file(dsl)?;

    an_attachment_is_found_by_its_file_its_download_and_its_preview(dsl)?;

    the_messages_of_a_file_ref_hide_its_read_secret(dsl)?;

    files_are_created_stored_copied_and_deleted(dsl)?;

    Ok(())
}

/// A made-up `FileRef`, whose read secret, `5ec2e7`, a message shouldn't show.
fn a_file_ref(id: u128) -> FileRef {
    FileRef::new(FileId(id), 0x5ec2e7)
}

/// Fails unless `message` names `file_ref` as its `Debug` does, without its read secret, which
/// its `Display` prints.
fn names_without_its_read_secret(message: &str, file_ref: &FileRef) -> Result<(), String> {
    if message.contains(&file_ref.to_string()) || !message.contains(&format!("{file_ref:?}")) {
        return Err(format!(
            "The message should name {file_ref:?} without its read secret! Got:\n{message}"
        ));
    }

    Ok(())
}

/// Fails with the message of `result`'s error, or because it has none.
fn the_message_of<R: fmt::Debug>(
    result: Result<R, SpacetimeDSLError>,
    what: &str,
) -> Result<String, String> {
    match result {
        Ok(found) => Err(format!("{what} should fail! Got:\n{found:?}")),
        Err(error) => Ok(error.to_string()),
    }
}

fn the_messages_of_a_file_ref_hide_its_read_secret<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    let missing = a_file_ref(10);

    names_without_its_read_secret(
        &the_message_of(
            dsl.get_shared_file_by_download(&SharedFileDownload::new(missing)),
            "Finding a shared file by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.get_attachment_by_download(&missing),
            "Finding an attachment by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.get_mirror_by_download(&missing),
            "Finding a mirror by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.delete_attachment_by_download(&missing),
            "Deleting an attachment by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.delete_mirror_by_download(&missing),
            "Deleting a mirror by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.delete_stored_file_by_download(&missing),
            "Deleting a stored file by a download that no row holds",
        )?,
        &missing,
    )?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.create_shared_file_comment(CreateSharedFileComment {
                download: SharedFileDownload::new(missing),
                text: "On nothing".to_string(),
            }),
            "Commenting on a download that no shared file holds",
        )?,
        &missing,
    )?;

    let attached = a_file_ref(11);

    dsl.create_attachment(CreateAttachment {
        file: FileId(11),
        download: attached,
        preview: a_file_ref(12),
    })
    .map_err(|error| format!("Should attach a file! Got:\n{error}"))?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.create_attachment(CreateAttachment {
                file: FileId(13),
                download: attached,
                preview: a_file_ref(14),
            }),
            "Attaching a second file with the download of the first",
        )?,
        &attached,
    )?;

    let mirrored = a_file_ref(17);

    dsl.create_mirror(CreateMirror { download: mirrored })
        .map_err(|error| format!("Should mirror a download! Got:\n{error}"))?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.create_mirror(CreateMirror { download: mirrored }),
            "Mirroring the same download twice",
        )?,
        &mirrored,
    )?;

    let bookmarked = a_file_ref(15);

    dsl.create_bookmark(CreateBookmark {
        download: bookmarked,
        page: 1,
    })
    .map_err(|error| format!("Should bookmark a page! Got:\n{error}"))?;

    names_without_its_read_secret(
        &the_message_of(
            dsl.create_bookmark(CreateBookmark {
                download: bookmarked,
                page: 1,
            }),
            "Bookmarking the same page of the same download twice",
        )?,
        &bookmarked,
    )?;

    let archived = a_file_ref(16);

    let archive = dsl
        .create_file_archive(CreateFileArchive {
            download: FileArchiveDownload::new(archived),
        })
        .map_err(|error| format!("Should archive a file! Got:\n{error}"))?;

    let deletion = dsl
        .delete_file_archive_by_download(archive.get_download())
        .map_err(|error| format!("Should delete the archive! Got:\n{error}"))?;

    names_without_its_read_secret(&deletion.to_string(), &archived)?;

    let csv = deletion.to_csv();

    let quoted_row_value = format!("\"{archived:?}\"");

    if !csv
        .lines()
        .nth(1)
        .is_some_and(|row| row.ends_with(&quoted_row_value))
    {
        return Err(format!(
            "The CSV of a deletion result should quote a row value that holds a comma, as {quoted_row_value}! Got:\n{csv}"
        ));
    }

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
        download: shared_file.get_download(),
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

fn files_are_created_stored_copied_and_deleted<T: WriteContext>(
    dsl: &DSL<'_, T>,
) -> Result<(), String> {
    if dsl.ctx().env().RUN_FILE_STORAGE_TESTS() == Some(FileStorageTests::Skip) {
        return Ok(());
    }

    let files = dsl.ctx().files();

    let file = files
        .create(
            b"Minutes of the meeting".to_vec(),
            Some("text/plain".to_string()),
        )
        .map_err(|error| format!("Should create a file! Got:\n{error}"))?;

    let download = files
        .reference(file)
        .ok_or("Should reference the created file!")?;

    dsl.create_stored_file(CreateStoredFile { file, download })
        .map_err(|error| format!("Should store the created file! Got:\n{error}"))?;

    match dsl.create_stored_file(CreateStoredFile {
        file: FileId(0x5ec2e7),
        download: a_file_ref(20),
    }) {
        Err(SpacetimeDSLError::Error(message)) if message == NO_SUCH_FILE => {}
        other => {
            return Err(format!(
                "The before_insert hook should refuse a file that doesn't exist with {NO_SUCH_FILE:?}! Got:\n{other:?}"
            ));
        }
    }

    let copy = files
        .copy(file)
        .map_err(|error| format!("Should copy the file! Got:\n{error}"))?;

    let deleted = files
        .delete(copy)
        .map_err(|error| format!("Should delete the copy! Got:\n{error}"))?;

    if !deleted || files.reference(copy).is_some() {
        return Err("The copy should be gone once deleted!".to_string());
    }

    Ok(())
}
