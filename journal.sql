-- Separate protected local database. No portable imports.
CREATE TABLE IF NOT EXISTS changes (
 id INTEGER PRIMARY KEY,
 session_id TEXT NOT NULL,
 target TEXT NOT NULL,
 old_state TEXT NOT NULL,
 requested TEXT NOT NULL,
 phase TEXT NOT NULL CHECK(phase IN ('prepared','applied','restored','conflict','failed')),
 temporary INTEGER NOT NULL CHECK(temporary IN (0,1)),
 created INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS pending ON changes(temporary,phase,id);
CREATE TABLE IF NOT EXISTS excluded_updates (
 package TEXT PRIMARY KEY COLLATE NOCASE
);
CREATE TABLE IF NOT EXISTS ignored_scan_hashes(
 digest TEXT PRIMARY KEY CHECK(length(digest)=64),
 created INTEGER NOT NULL
);
