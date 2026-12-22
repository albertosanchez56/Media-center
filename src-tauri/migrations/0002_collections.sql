-- Migración 2, colecciones de una biblioteca. No modifica la migración 1.

CREATE TABLE collections (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    library TEXT NOT NULL CHECK (library IN ('music', 'video', 'movie')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
) STRICT;

CREATE TABLE collection_items (
    collection_id INTEGER NOT NULL REFERENCES collections (id) ON DELETE CASCADE,
    media_item_id INTEGER NOT NULL REFERENCES media_items (id) ON DELETE CASCADE,
    PRIMARY KEY (collection_id, media_item_id)
) STRICT;
