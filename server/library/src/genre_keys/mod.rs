//! Brings stored genre keys up to date with [`genre_key`] at start, so a
//! library scanned before a genre's names were joined shows them as one
//! without a rescan. Tags and files are left alone.

pub(crate) mod sql;

use droppedneedle_kernel::db::{Db, DbError, Lane};
use rusqlite::params;

use crate::management::genre::genre_key;

/// Genre rows one write moves.
const ROWS_PER_WRITE: i64 = 2_000;

/// Re-key every stored genre whose key is out of date and return how many
/// keys moved. A track tagged with two names of one genre keeps one of them.
/// Stopping part way is safe: the next start moves the rest.
pub(crate) async fn refresh(db: &Db) -> Result<usize, DbError> {
    let stored: Vec<String> = db
        .read("library.genre_keys.stored", |conn| {
            let mut statement = conn.prepare(sql::STORED_KEYS.text())?;
            let keys = statement.query_map([], |row| row.get(0))?;
            Ok::<_, DbError>(keys.collect::<rusqlite::Result<_>>()?)
        })
        .await?;
    let mut moved = 0;
    for old in stored {
        let new = genre_key(&old);
        if new.is_empty() || new == old {
            continue;
        }
        while move_some(db, old.clone(), new.clone()).await? > 0 {}
        moved += 1;
    }
    Ok(moved)
}

/// One bounded write from key `old` to `new`: how many rows it settled.
async fn move_some(db: &Db, old: String, new: String) -> Result<usize, DbError> {
    db.write(Lane::Background, "library.genre_keys.move", move |tx| {
        let settled = tx.execute(sql::DROP_DOUBLES.text(), params![old, new, ROWS_PER_WRITE])?
            + tx.execute(sql::MOVE_KEYS.text(), params![old, new, ROWS_PER_WRITE])?;
        if settled > 0 {
            crate::catalog_revision::bump_catalog(tx)?;
        }
        Ok::<_, DbError>(settled)
    })
    .await
}
