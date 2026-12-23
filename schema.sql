PRAGMA foreign_keys = ON;
BEGIN;
CREATE TABLE IF NOT EXISTS history (
 id INTEGER PRIMARY KEY,
 category TEXT NOT NULL CHECK (category IN ('sensors','diagnostics','session','benchmark','scan','optimization')),
 recorded INTEGER NOT NULL,
 summary TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS history_expiry ON history(category, recorded);
CREATE TABLE IF NOT EXISTS retention (
 category TEXT PRIMARY KEY,
 days INTEGER NOT NULL CHECK(days BETWEEN 1 AND 3650)
);
INSERT OR IGNORE INTO retention VALUES
 ('sensors',7), ('diagnostics',14), ('session',30), ('benchmark',90), ('scan',90), ('optimization',90);
CREATE TABLE IF NOT EXISTS preferences (
 name TEXT PRIMARY KEY,
 value TEXT NOT NULL
);
COMMIT;

CREATE TABLE IF NOT EXISTS measurements(
  session INTEGER NOT NULL REFERENCES history(id) ON DELETE CASCADE,
  elapsed_ms INTEGER NOT NULL,
  cpu REAL,
  gpu REAL,
  ram_mib INTEGER,
  PRIMARY KEY(session,elapsed_ms)
);
