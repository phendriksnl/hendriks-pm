CREATE TABLE IF NOT EXISTS bezoekers (
    id TEXT PRIMARY KEY,
    eerste_keer INTEGER NOT NULL,
    laatste_keer INTEGER NOT NULL,
    browser TEXT NOT NULL DEFAULT '',
    browser_versie TEXT NOT NULL DEFAULT '',
    os TEXT NOT NULL DEFAULT '',
    os_versie TEXT NOT NULL DEFAULT '',
    toestel TEXT NOT NULL DEFAULT '',
    toestel_type TEXT NOT NULL DEFAULT '',
    taal TEXT NOT NULL DEFAULT '',
    scherm TEXT NOT NULL DEFAULT '',
    land_code TEXT NOT NULL DEFAULT '',
    land TEXT NOT NULL DEFAULT '',
    regio TEXT NOT NULL DEFAULT '',
    stad TEXT NOT NULL DEFAULT '',
    latitude REAL,
    longitude REAL,
    tijdzone TEXT NOT NULL DEFAULT '',
    asn TEXT NOT NULL DEFAULT '',
    organisatie TEXT NOT NULL DEFAULT '',
    ip_versie INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS sessies (
    id TEXT PRIMARY KEY,
    bezoeker_id TEXT NOT NULL REFERENCES bezoekers(id) ON DELETE CASCADE,
    start INTEGER NOT NULL,
    eind INTEGER NOT NULL,
    paginaweergaven INTEGER NOT NULL DEFAULT 0,
    bron TEXT NOT NULL DEFAULT '',
    verwijzer TEXT NOT NULL DEFAULT '',
    campagne TEXT NOT NULL DEFAULT '',
    landplaats TEXT NOT NULL DEFAULT '',
    uitgangspagina TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_sessies_bezoeker ON sessies(bezoeker_id, start);
CREATE INDEX IF NOT EXISTS idx_sessies_start ON sessies(start);
CREATE TABLE IF NOT EXISTS paginaweergaven (
    id TEXT PRIMARY KEY,
    sessie_id TEXT NOT NULL REFERENCES sessies(id) ON DELETE CASCADE,
    bezoeker_id TEXT NOT NULL REFERENCES bezoekers(id) ON DELETE CASCADE,
    tijd INTEGER NOT NULL,
    pad TEXT NOT NULL,
    titel TEXT NOT NULL DEFAULT '',
    verwijzer TEXT NOT NULL DEFAULT '',
    bron TEXT NOT NULL DEFAULT '',
    duur_ms INTEGER NOT NULL DEFAULT 0,
    scroll_pct INTEGER NOT NULL DEFAULT 0,
    inkomst INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_paginaweergaven_tijd ON paginaweergaven(tijd);
CREATE INDEX IF NOT EXISTS idx_paginaweergaven_bezoeker ON paginaweergaven(bezoeker_id, tijd);
CREATE INDEX IF NOT EXISTS idx_paginaweergaven_sessie ON paginaweergaven(sessie_id);
CREATE TABLE IF NOT EXISTS klikken (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    sessie_id TEXT NOT NULL REFERENCES sessies(id) ON DELETE CASCADE,
    bezoeker_id TEXT NOT NULL REFERENCES bezoekers(id) ON DELETE CASCADE,
    tijd INTEGER NOT NULL,
    pad TEXT NOT NULL DEFAULT '',
    doel TEXT NOT NULL,
    soort TEXT NOT NULL DEFAULT 'extern'
);
CREATE INDEX IF NOT EXISTS idx_klikken_tijd ON klikken(tijd);
CREATE INDEX IF NOT EXISTS idx_klikken_bezoeker ON klikken(bezoeker_id, tijd);
CREATE TABLE IF NOT EXISTS beheer_sessies (
    token TEXT PRIMARY KEY,
    verloopt INTEGER NOT NULL
);
