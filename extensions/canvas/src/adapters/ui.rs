//! The UI bundle of `canvas`, embedded in the crate at compile time
//! (build.rs) and served under `/ext/canvas/ui/`: `canvas.js`, the chunks it
//! loads on demand (`chunks/…`, Excalidraw), and Excalidraw's fonts
//! (`fonts/…`, served here so that nothing is fetched from a CDN). React is
//! not in it: the bundle imports it by a bare specifier, which the core's
//! import map resolves to the front's React.

use pdo_extension_kit::axum::extract::Path;
use pdo_extension_kit::axum::http::{header, StatusCode};
use pdo_extension_kit::axum::response::{IntoResponse, Response};

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/canvas-ui-files.rs"));
}

/// The path of the bundle, under `/ext/canvas`.
pub const BUNDLE_PATH: &str = "/ui/canvas.js";

/// The path of the bundle's files, under `/ext/canvas`.
pub const FILES_PATH: &str = "/ui/{*file}";

/// The major of React the bundle is built against (`ui/package.json`).
pub const REACT_MAJOR: u32 = 19;

/// The name under which the bundle exports the page of `canvas` (`topbar/end`).
pub const PAGE_COMPONENT: &str = "CanvasPage";

/// The icon `canvas` serves (an SVG the core draws as a mask, in the text's
/// colour), under `/ext/canvas`.
pub const ICON_PATH: &str = "/icon.svg";

/// `NotebookPen` of lucide: a notebook and a pen, for taking notes.
const ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13.4 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-7.4"/><path d="M2 6h4"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><path d="M21.378 5.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/></svg>"##;

/// The icon of `canvas` in the top bar.
pub async fn icon() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        ICON,
    )
        .into_response()
}

/// The content type of a file of the bundle, by its extension.
fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

/// Excalidraw's fonts in the bundle (`fonts/<Family>/….woff2`), with their
/// path: what the rasterizer draws texts with.
pub fn fonts() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    embedded::FILES
        .iter()
        .copied()
        .filter(|(path, _)| path.starts_with("fonts/") && path.ends_with(".woff2"))
}

/// A file of the bundle: `canvas.js`, a chunk, a font.
pub async fn file(Path(path): Path<String>) -> Response {
    let Some((_, content)) = embedded::FILES.iter().find(|(name, _)| *name == path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // `canvas.js` changes with the binary: never a stale copy in cache. A chunk
    // carries the hash of its content in its name; a font, not always (a day).
    let cache = if path.starts_with("chunks/") {
        "public, max-age=31536000, immutable"
    } else if path.starts_with("fonts/") {
        "public, max-age=86400"
    } else {
        "no-cache"
    };
    (
        [
            (header::CONTENT_TYPE, content_type(&path)),
            (header::CACHE_CONTROL, cache),
        ],
        *content,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_fonts_and_scripts_with_their_type() {
        assert_eq!(
            content_type("fonts/Virgil/Virgil-Regular.woff2"),
            "font/woff2"
        );
        assert_eq!(content_type("canvas.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("x.bin"), "application/octet-stream");
    }
}
