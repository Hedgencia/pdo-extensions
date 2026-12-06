-- The Canvases and their scene (CAN-2). A Canvas is in at most one Projet of
-- the core (`project_id`, NULL: no Projet), active or in the Trash
-- (`trashed_at`). Its scene is its Excalidraw Elements, one row each, kept
-- with their version and version nonce (the reconciliation of ADR-0011),
-- deleted ones included (`deleted`); and the binary files its images point to,
-- stored once per Canvas, addressed by their Excalidraw id.
CREATE TABLE canvases (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    project_id    TEXT,
    background    TEXT,
    scene_version INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL,
    created_by    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    trashed_at    TEXT,
    trashed_by    TEXT
);

CREATE INDEX canvases_project ON canvases (project_id);

CREATE TABLE elements (
    canvas_id     TEXT NOT NULL REFERENCES canvases (id) ON DELETE CASCADE,
    id            TEXT NOT NULL,
    version       INTEGER NOT NULL,
    version_nonce INTEGER NOT NULL,
    -- Excalidraw's fractional index: the stacking order, bottom first.
    fractional_index TEXT,
    deleted       INTEGER NOT NULL DEFAULT 0,
    data          TEXT NOT NULL,
    -- The order of arrival, for Elements without a fractional index.
    position      INTEGER NOT NULL,
    PRIMARY KEY (canvas_id, id)
);

CREATE TABLE files (
    canvas_id  TEXT NOT NULL REFERENCES canvases (id) ON DELETE CASCADE,
    id         TEXT NOT NULL,
    mime_type  TEXT NOT NULL,
    created    INTEGER NOT NULL,
    bytes      BLOB NOT NULL,
    PRIMARY KEY (canvas_id, id)
);
