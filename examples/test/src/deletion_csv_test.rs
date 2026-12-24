//! The CSV of a deletion result, which other programs read.
//!
//! The titles hold what means something in a CSV, a comma, quotes and a line break, once in the
//! deleted row and once in a row that the cascade deletes with it.

use crate::spacetimedsl::prelude::*;

#[spacetimedsl::dsl(plural_accessor = albums, method(update = false, delete = true))]
#[spacetimedb::table(accessor = album)]
pub struct Album {
    #[primary_key]
    #[create_wrapper]
    #[referenced_by(path = crate::deletion_csv_test, table = song)]
    title: String,
}

#[spacetimedsl::dsl(plural_accessor = songs, method(update = false, delete = true))]
#[spacetimedb::table(accessor = song)]
pub struct Song {
    #[primary_key]
    #[create_wrapper]
    title: String,

    #[index(btree)]
    #[use_wrapper(AlbumTitle)]
    #[foreign_key(path = crate::deletion_csv_test, table = album, column = title, on_delete = Delete)]
    album_title: String,
}

const ALBUM_TITLE: &str = r#"Hits, "Live""#;

const SONG_TITLE: &str = "Intro\nand Welcome";

/// Python's `csv` module reads three records of six fields from it, each title as it is above.
const EXPECTED_CSV: &str = r#"entry_id,parent_entry_id,table_name,column_name,strategy,row_value
1,0,album,title,Delete,"Hits, ""Live"""
2,1,song,album_title,Delete,"Intro
and Welcome"
"#;

pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    dsl.create_album(CreateAlbum {
        title: ALBUM_TITLE.to_string(),
    })
    .map_err(|error| format!("Should create an album! Got:\n{error}"))?;

    dsl.create_song(CreateSong {
        title: SONG_TITLE.to_string(),
        album_title: AlbumTitle::new(ALBUM_TITLE.to_string()),
    })
    .map_err(|error| format!("Should create a song of the album! Got:\n{error}"))?;

    let csv = dsl
        .delete_album_by_title(ALBUM_TITLE)
        .map_err(|error| format!("Should delete the album with its song! Got:\n{error}"))?
        .to_csv();

    if csv != EXPECTED_CSV {
        return Err(format!(
            "The CSV of the deletion should be:\n{EXPECTED_CSV}\nGot:\n{csv}"
        ));
    }

    Ok(())
}
