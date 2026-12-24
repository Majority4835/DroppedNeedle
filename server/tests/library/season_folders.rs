//! Season libraries: a folder's music leaves the library as its season
//! ends and is back, with its history, as it starts.

use std::sync::Arc;

use droppedneedle_kernel::clock::Clock;
use droppedneedle_kernel::db::{Db, DbError, Lane};
use droppedneedle_kernel::runtime_config::ConfigStore;
use droppedneedle_kernel::runtime_config::secret_sections::{
    LibraryRoot, LibrarySeason, TypedLibrary, WinterMonths,
};
use droppedneedle_kernel::test_support::ManualClock;
use droppedneedle_library::seasons::{Seasons, Switched};
use jiff::tz::TimeZone;

use crate::common::ScratchDir;

/// Noon UTC on the first of a month, and the last hours of November.
const JULY: i64 = 1_782_907_200_000;
const DECEMBER: i64 = 1_796_126_400_000;
const JANUARY: i64 = 1_798_804_800_000;
/// 30 November 2026, 14:00 UTC: already December eleven hours east.
const LATE_NOVEMBER: i64 = 1_796_047_200_000;

struct Rig {
    _scratch: ScratchDir,
    _runtime: droppedneedle_kernel::db::DbRuntime,
    db: Db,
    config: Arc<ConfigStore>,
    clock: Arc<ManualClock>,
}

fn root(id: &str, season: Option<LibrarySeason>) -> LibraryRoot {
    LibraryRoot {
        id: id.to_owned(),
        path: format!("/{id}"),
        label: id.to_owned(),
        season,
        ..LibraryRoot::default()
    }
}

impl Rig {
    /// Three folders of one album each: one for Christmas, one for winter
    /// and one for the whole year, each track played once.
    async fn new(tag: &str) -> Self {
        let scratch = ScratchDir::new(tag);
        let runtime = crate::common::scratch_runtime(&scratch.join("app.db")).await;
        let db = runtime.db().clone();
        db.write(Lane::Foreground, "seed seasons", |tx| {
            tx.execute_batch(
                "INSERT INTO auth_users (id, display_name, created_at) VALUES ('u1', 'One', 1);
                 INSERT INTO local_artists (id, display_name, folded_name, kind, created_at, updated_at)
                   VALUES ('ar1', 'Artist', 'artist', 'group', 0, 0);",
            )?;
            for folder in ["christmas", "winter", "main"] {
                tx.execute(
                    "INSERT INTO local_albums (id, root_id, grouping_key, title, title_folded, \
                     album_artist_id, grouping_source, created_at, updated_at) \
                     VALUES ('al-' || ?1, ?1, ?1, ?1, ?1, 'ar1', 'automatic', 0, 0)",
                    [folder],
                )?;
                tx.execute(
                    "INSERT INTO local_tracks (id, local_album_id, root_id, file_path, \
                     relative_path, path_hash, file_size_bytes, file_mtime_ns, stat_revision, \
                     title, title_folded, album_title, album_title_folded, file_format, \
                     ingest_source, imported_at, membership_source, availability) \
                     VALUES (?1, 'al-' || ?1, ?1, '/' || ?1 || '/a.flac', 'a.flac', ?1, 1, 0, 's', \
                     ?1, ?1, ?1, ?1, 'flac', 'scan', 0, 'automatic', 'indexed')",
                    [folder],
                )?;
                tx.execute(
                    "INSERT INTO library_play_history (id, user_id, local_track_id, \
                     local_album_id, artist_name, track_name, played_at) \
                     VALUES ('p-' || ?1, 'u1', ?1, 'al-' || ?1, 'Artist', ?1, 100)",
                    [folder],
                )?;
            }
            Ok::<_, DbError>(())
        })
        .await
        .expect("library seeds");
        let platform = crate::common::TestPlatform::on(&db, &scratch).build().await;
        let rig = Self {
            _scratch: scratch,
            _runtime: runtime,
            db,
            config: platform.settings.clone(),
            clock: Arc::new(ManualClock::at(JULY)),
        };
        rig.save(
            [
                root("christmas", Some(LibrarySeason::Christmas)),
                root("winter", Some(LibrarySeason::Winter)),
                root("main", None),
            ],
            WinterMonths::DecemberToFebruary,
        );
        rig
    }

    fn save(&self, roots: [LibraryRoot; 3], winter: WinterMonths) {
        self.config
            .save_secret_blocking(TypedLibrary {
                library_roots: roots.to_vec(),
                winter,
                ..TypedLibrary::default()
            })
            .expect("library settings save");
    }

    /// Run the loop's turn at `now`, in `zone`.
    async fn switch_in(&self, now: i64, zone: TimeZone) -> Switched {
        self.clock.set(now);
        Seasons::new(
            self.db.clone(),
            Arc::clone(&self.clock) as Arc<dyn Clock>,
            self.config.live(),
            zone,
        )
        .switch(|| true)
        .await
        .expect("seasons switch")
    }

    async fn switch(&self, now: i64) -> Switched {
        self.switch_in(now, TimeZone::UTC).await
    }

    /// The tracks in the library, by id.
    async fn listed(&self) -> Vec<String> {
        self.texts("SELECT id FROM local_tracks WHERE availability = 'indexed' ORDER BY id")
            .await
    }

    async fn texts(&self, sql: &'static str) -> Vec<String> {
        self.db
            .read("test.seasons", move |conn| {
                Ok::<_, DbError>(
                    conn.prepare(sql)?
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()?,
                )
            })
            .await
            .expect("rows read")
    }

    async fn run(&self, sql: &'static str) {
        self.db
            .write(Lane::Foreground, "test.seasons", move |tx| {
                tx.execute_batch(sql).map_err(DbError::from)
            })
            .await
            .expect("statement runs");
    }
}

/// Through the year: both season folders rest in July, both are in the
/// library in December, and January keeps only winter's. A turn with
/// nothing to do changes nothing, and the plays stay throughout.
#[tokio::test]
async fn season_folders_follow_the_calendar() {
    let rig = Rig::new("season-calendar").await;
    let done = rig.switch(JULY).await;
    assert_eq!(
        done,
        Switched {
            rested: 2,
            woken: 0
        }
    );
    assert_eq!(rig.listed().await, ["main"]);
    assert_eq!(
        rig.texts("SELECT id FROM local_albums WHERE has_indexed_track = 1")
            .await,
        ["al-main"],
        "an album of a resting folder is in no list"
    );
    assert_eq!(rig.switch(JULY).await, Switched::default());

    assert_eq!(
        rig.switch(DECEMBER).await,
        Switched {
            rested: 0,
            woken: 2
        }
    );
    assert_eq!(rig.listed().await, ["christmas", "main", "winter"]);

    rig.switch(JANUARY).await;
    assert_eq!(rig.listed().await, ["main", "winter"]);
    assert_eq!(
        rig.texts("SELECT local_track_id FROM library_play_history ORDER BY 1")
            .await,
        ["christmas", "main", "winter"]
    );
}

/// Winter falls in the months the setting names, and a month starts at
/// midnight where the server is.
#[tokio::test]
async fn winter_and_midnight_are_the_servers_own() {
    let rig = Rig::new("season-south").await;
    rig.save(
        [
            root("christmas", Some(LibrarySeason::Christmas)),
            root("winter", Some(LibrarySeason::Winter)),
            root("main", None),
        ],
        WinterMonths::JuneToAugust,
    );
    rig.switch(JULY).await;
    assert_eq!(rig.listed().await, ["main", "winter"]);

    rig.switch(LATE_NOVEMBER).await;
    assert_eq!(rig.listed().await, ["main"]);
    rig.switch_in(LATE_NOVEMBER, TimeZone::fixed(jiff::tz::offset(11)))
        .await;
    assert_eq!(rig.listed().await, ["christmas", "main"]);
}

/// Only what the season took out comes back: a track a person excluded
/// while it rested stays out, and so does one that was missing. Taking the
/// season off the folder brings the rest back at any time of year.
#[tokio::test]
async fn a_season_brings_back_only_what_it_took() {
    let rig = Rig::new("season-only-its-own").await;
    rig.run("UPDATE local_tracks SET availability = 'missing', missing_at = 1 WHERE id = 'winter'")
        .await;
    rig.switch(JULY).await;
    rig.run("UPDATE local_tracks SET manual_excluded = 1 WHERE id = 'christmas'")
        .await;
    rig.switch(DECEMBER).await;
    assert_eq!(rig.listed().await, ["main"]);

    rig.run("UPDATE local_tracks SET manual_excluded = 0, availability = 'indexed'")
        .await;
    rig.switch(JULY).await;
    assert_eq!(rig.listed().await, ["main"]);
    rig.save(
        [
            root("christmas", None),
            root("winter", None),
            root("main", None),
        ],
        WinterMonths::DecemberToFebruary,
    );
    rig.switch(JULY).await;
    assert_eq!(rig.listed().await, ["christmas", "main", "winter"]);
}

/// Nothing switches under a running scan; the next turn after it does.
#[tokio::test]
async fn a_running_scan_is_waited_for() {
    let rig = Rig::new("season-scan").await;
    rig.run(
        "INSERT INTO library_scan_runs (id, kind, trigger, state, phase, aggregate_scope, \
         queued_at, updated_at) \
         VALUES ('r1', 'incremental', 'manual', 'queued', 'queued', 'all', 1, 1)",
    )
    .await;
    assert_eq!(rig.switch(JULY).await, Switched::default());
    rig.run("DELETE FROM library_scan_runs").await;
    assert_eq!(rig.switch(JULY).await.rested, 2);
}
