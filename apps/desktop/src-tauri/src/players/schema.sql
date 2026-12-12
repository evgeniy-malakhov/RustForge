PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
PRAGMA busy_timeout=5000;
CREATE TABLE IF NOT EXISTS player (
 instance TEXT NOT NULL, steam TEXT NOT NULL, name TEXT NOT NULL DEFAULT '',
 ip TEXT NOT NULL DEFAULT '', system TEXT NOT NULL DEFAULT '', phase TEXT NOT NULL DEFAULT 'offline',
 first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL, ping INTEGER, enrichment TEXT NOT NULL DEFAULT '{}',
 PRIMARY KEY(instance,steam)
);
CREATE INDEX IF NOT EXISTS roster ON player(instance,phase,last_seen);
CREATE TABLE IF NOT EXISTS session (instance TEXT NOT NULL, steam TEXT NOT NULL, started INTEGER NOT NULL, ended INTEGER);
CREATE UNIQUE INDEX IF NOT EXISTS one_open_session ON session(instance,steam) WHERE ended IS NULL;
CREATE INDEX IF NOT EXISTS player_sessions ON session(instance,steam,started);
CREATE INDEX IF NOT EXISTS instance_session_time ON session(instance,started,ended);
CREATE TABLE IF NOT EXISTS event (
 id INTEGER PRIMARY KEY, instance TEXT NOT NULL, at INTEGER NOT NULL, kind TEXT NOT NULL,
 steam TEXT NOT NULL, other TEXT NOT NULL, weapon TEXT NOT NULL, distance REAL, headshot INTEGER NOT NULL DEFAULT 0, data TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS events_period ON event(instance,kind,at);
CREATE INDEX IF NOT EXISTS player_events ON event(instance,steam,at);
CREATE INDEX IF NOT EXISTS opponent_events ON event(instance,other,at);
CREATE TABLE IF NOT EXISTS cursor(instance TEXT PRIMARY KEY,cursor INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS telemetry_gap(instance TEXT PRIMARY KEY,through INTEGER NOT NULL,detected INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS chat_retention ON event(at) WHERE kind='chat';
CREATE TABLE IF NOT EXISTS sanction (
 id INTEGER PRIMARY KEY, instance TEXT NOT NULL, steam TEXT NOT NULL, kind TEXT NOT NULL,
 at INTEGER NOT NULL, expires INTEGER, ended INTEGER, actor TEXT NOT NULL, reason TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS active_sanctions ON sanction(instance,steam,kind,ended);
CREATE TABLE IF NOT EXISTS native_ban(
 instance TEXT NOT NULL, steam TEXT NOT NULL, name TEXT NOT NULL, reason TEXT NOT NULL, expires INTEGER,
 PRIMARY KEY(instance,steam)
);
CREATE TABLE IF NOT EXISTS loadout(instance TEXT NOT NULL,name TEXT NOT NULL,data TEXT NOT NULL,PRIMARY KEY(instance,name));
