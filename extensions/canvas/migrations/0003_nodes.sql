-- The Nodes de canvas (CAN-5, ADR-0010): an Agent or a Terminal posed on a
-- Canvas, shown in its scene by an `embeddable` Element whose link carries the
-- node's id. Its session is a Session hébergée of the core, under the key
-- `id`: once started, the core holds its configuration, its folder and who
-- started it; until then, the node keeps what its form says (`folder` NULL:
-- the default folder, the primary repository of the Canvas's Projet, else the
-- home; `harness`, `model`, `effort` NULL: the instance's default).
CREATE TABLE nodes (
    id         TEXT PRIMARY KEY,
    canvas_id  TEXT NOT NULL REFERENCES canvases (id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('agent', 'terminal')),
    name       TEXT NOT NULL,
    folder     TEXT,
    harness    TEXT,
    model      TEXT,
    effort     TEXT,
    prompt     TEXT,
    created_at TEXT NOT NULL,
    created_by TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX nodes_canvas ON nodes (canvas_id);
