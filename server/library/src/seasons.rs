//! Season libraries: a library folder set to Christmas or winter is in the
//! library only while that season is on.
//!
//! The switch is a track state, not a filter. Off season, the folder's
//! indexed tracks become `excluded`, which every list, search, mix, station
//! and player app already leaves out; in season they are indexed again.
//! Files are not touched, and plays, ratings, favorites and playlist places
//! stay with the track, as they do for a track a person excludes.

use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::params;

use crate::sql;
use droppedneedle_kernel::clock::Clock;
use droppedneedle_kernel::db::writer::Lane;
use droppedneedle_kernel::db::{Db, DbError};
use droppedneedle_kernel::jobs::{Next, Tick, TickCtx, TickError, TickResult};
use droppedneedle_kernel::runtime_config::Live;
use droppedneedle_kernel::runtime_config::secret_sections::TypedLibrary;

/// The season loop's name on the supervisor.
pub const JOB_NAME: &str = "library-seasons";
/// The wakeup a library settings save sends the loop.
pub const WAKEUP: &str = "library-seasons";
/// How often the loop looks at the calendar, and for tracks a scan added
/// to a folder whose season is off.
pub(crate) const EVERY: Duration = Duration::from_secs(300);
/// Row code of a turn that failed on the database.
const FAILED: &str = "SEASONS_FAILED";
/// Tracks one transaction switches.
const CHUNK: usize = 500;

/// What a turn changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Switched {
    /// Tracks taken out until their season.
    pub rested: usize,
    /// Tracks brought back.
    pub woken: usize,
}

/// Switches season libraries with the calendar.
#[derive(Clone)]
pub struct Seasons {
    db: Db,
    clock: Arc<dyn Clock>,
    settings: Live<TypedLibrary>,
    zone: TimeZone,
}

impl Seasons {
    /// Seasons by the months of `zone`, the server's own.
    pub fn new(
        db: Db,
        clock: Arc<dyn Clock>,
        settings: Live<TypedLibrary>,
        zone: TimeZone,
    ) -> Self {
        Self {
            db,
            clock,
            settings,
            zone,
        }
    }

    /// The folders whose season is off now. `None` while the settings or
    /// the clock cannot be read: nothing is switched on a guess.
    fn off(&self) -> Option<Vec<String>> {
        let settings = self.settings.read()?;
        let month = Timestamp::from_millisecond(self.clock.now_ms())
            .ok()?
            .to_zoned(self.zone.clone())
            .month();
        Some(
            settings
                .library_roots
                .iter()
                .filter(|root| {
                    root.season
                        .is_some_and(|season| !season.is_on(month, settings.winter))
                })
                .map(|root| root.id.clone())
                .collect(),
        )
    }

    /// Bring the library in line with the calendar, a chunk at a time.
    /// While a scan is queued or running nothing changes; the next turn
    /// carries on.
    pub async fn switch(&self, go_on: impl Fn() -> bool) -> Result<Switched, DbError> {
        let mut done = Switched::default();
        while go_on() {
            let Some(off) = self.off() else {
                break;
            };
            let now = self.clock.now_ms();
            let step = self
                .db
                .write(Lane::Bulk, "library.seasons", move |tx| {
                    let scanning: bool =
                        tx.query_row(sql::SCAN_ACTIVE_OR_FINISHING.text(), [], |row| row.get(0))?;
                    if scanning {
                        return Ok(Switched::default());
                    }
                    let step = switch_chunk(tx, &off, now)?;
                    if step != Switched::default() {
                        crate::catalog_revision::bump_catalog(tx)?;
                    }
                    Ok::<_, DbError>(step)
                })
                .await?;
            if step == Switched::default() {
                break;
            }
            done.rested += step.rested;
            done.woken += step.woken;
        }
        Ok(done)
    }
}

/// Switch at most [`CHUNK`] tracks: those due back first, then those of
/// the `off` folders.
fn switch_chunk(
    tx: &rusqlite::Transaction<'_>,
    off: &[String],
    now: i64,
) -> Result<Switched, DbError> {
    let mut step = Switched::default();
    let back: Vec<String> = tx
        .prepare_cached(sql::RESTING_IN_SEASON.text())?
        .query_map(
            params![serde_json::json!(off).to_string(), CHUNK as i64],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<_>>()?;
    for id in &back {
        step.woken += tx
            .prepare_cached(sql::WAKE_TRACK.text())?
            .execute(params![id])?;
    }
    for root_id in off {
        let room = CHUNK.saturating_sub(step.woken + step.rested);
        if room == 0 {
            break;
        }
        let ids: Vec<String> = tx
            .prepare_cached(sql::INDEXED_IN_SEASON_ROOT.text())?
            .query_map(params![root_id, room as i64], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for id in &ids {
            step.rested += tx
                .prepare_cached(sql::REST_TRACK.text())?
                .execute(params![id, now])?;
        }
    }
    Ok(step)
}

/// The loop's turn.
pub(crate) struct SeasonsTick(pub(crate) Seasons);

impl Tick for SeasonsTick {
    async fn tick(&mut self, ctx: &TickCtx) -> TickResult {
        let go_on = || {
            ctx.heartbeat();
            !ctx.token().is_cancelled()
        };
        match self.0.switch(go_on).await {
            Ok(done) => {
                if done != Switched::default() {
                    tracing::info!(
                        rested = done.rested,
                        woken = done.woken,
                        "season libraries switched"
                    );
                }
                Ok(Next::Continue)
            }
            Err(error) => Err(TickError::new(FAILED, error)),
        }
    }
}
