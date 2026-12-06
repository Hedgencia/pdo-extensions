//! What plugs `canvas` into the world: HTTP (`/ext/canvas/v1`) and its
//! WebSockets, the CLI (`pdo ext canvas`, a relay of the API), SQLite, the UI
//! bundle, the rasterizer of a scene's SVG (`resvg`), and the folder of the
//! images sent to nodes.

pub mod cli;
pub mod http;
pub mod live;
pub mod raster;
pub mod sends;
pub mod sqlite;
pub mod ui;
