-- The YouTube video a song was asked for with: the person was playing it
-- and chose to keep that copy. NULL for every other request.
ALTER TABLE request_history ADD COLUMN youtube_video_id TEXT;

PRAGMA user_version = 244;
