-- The image of a Canvas (CAN-4, ADR-0011): the SVG the browser exports when it
-- saves a new version of the scene, one per Canvas, the latest version kept;
-- where it lies in the Canvas (its top left corner `x`, `y` and its size, in
-- the Canvas's coordinates); `view` and `export` rasterize it in PNG.
CREATE TABLE renders (
    canvas_id     TEXT PRIMARY KEY REFERENCES canvases (id) ON DELETE CASCADE,
    scene_version INTEGER NOT NULL,
    x             REAL NOT NULL,
    y             REAL NOT NULL,
    width         REAL NOT NULL,
    height        REAL NOT NULL,
    svg           TEXT NOT NULL,
    rendered_at   TEXT NOT NULL,
    rendered_by   TEXT NOT NULL
);
