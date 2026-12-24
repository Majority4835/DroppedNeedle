-- Tracks of a season library that wait for their season. The season loop
-- sets the flag as it takes a track out of the library (availability
-- 'excluded') and clears it as it brings the track back, so a track a
-- person excluded, or one that went missing, is never brought back by it.
ALTER TABLE local_tracks ADD COLUMN season_resting INTEGER NOT NULL DEFAULT 0
    CHECK(season_resting IN (0,1));

-- The waiting tracks alone: empty in a library without season folders.
CREATE INDEX idx_local_tracks_season_resting
    ON local_tracks(root_id)
    WHERE season_resting = 1;

PRAGMA user_version = 243;
