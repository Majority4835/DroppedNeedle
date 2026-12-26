//! The genre key refresh's statements.

droppedneedle_kernel::sql! {
    /// Every distinct genre key, one index seek each.
    pub(super) STORED_KEYS = "WITH RECURSIVE keys(key) AS ( \
           SELECT MIN(folded_name) FROM local_track_genres \
           UNION ALL \
           SELECT (SELECT MIN(g.folded_name) FROM local_track_genres g WHERE g.folded_name > keys.key) \
           FROM keys WHERE keys.key IS NOT NULL) \
         SELECT key FROM keys WHERE key IS NOT NULL";
    /// Drop up to `?3` rows with key `?1` whose track already has key `?2`.
    pub(super) DROP_DOUBLES = "DELETE FROM local_track_genres WHERE folded_name = ?1 \
         AND local_track_id IN (SELECT o.local_track_id FROM local_track_genres o \
           WHERE o.folded_name = ?1 AND EXISTS (SELECT 1 FROM local_track_genres n \
             WHERE n.local_track_id = o.local_track_id AND n.folded_name = ?2) LIMIT ?3)";
    /// Move up to `?3` rows from key `?1` to `?2`, leaving a track that
    /// already has `?2` for [`DROP_DOUBLES`].
    pub(super) MOVE_KEYS = "UPDATE OR IGNORE local_track_genres SET folded_name = ?2 \
         WHERE folded_name = ?1 AND local_track_id IN (SELECT o.local_track_id \
           FROM local_track_genres o WHERE o.folded_name = ?1 LIMIT ?3)";
}
