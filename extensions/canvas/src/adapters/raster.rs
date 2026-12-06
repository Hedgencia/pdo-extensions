//! The rasterizer of `canvas` (ADR-0011): the SVG a browser exported of a
//! scene, turned into a PNG by `resvg`, its texts in Excalidraw's fonts.
//!
//! The fonts are those the UI bundle serves (`fonts/<Family>/…woff2`, under
//! the SIL Open Font License), decoded once to TrueType: `resvg` reads neither
//! WOFF2 nor the `@font-face` an SVG inlines. Excalidraw splits a family into
//! several files by Unicode range: a character missing from the face chosen is
//! looked for in the other faces of its family first, then in the system's
//! fonts (an emoji, a CJK text: Xiaolai is not in the bundle).
//!
//! The SVG comes from a browser without its fonts (Excalidraw would subset
//! them in a worker the bundle cannot start, on every save): exported as a
//! file, it gets the WOFF2 files of the families it uses, each with the
//! characters it covers (`unicode-range`), as Excalidraw inlines them.
//!
//! An `<image>` reads only a `data:` URL, never a file of the daemon's machine
//! nor the network.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::{Arc, OnceLock};

use base64::Engine;

use resvg::tiny_skia::{Color, Pixmap, Transform};
use resvg::usvg::fontdb::{Database, Source, ID};
use resvg::usvg::{self, FontResolver, ImageHrefResolver};
use skrifa::MetadataProvider;

use crate::application::{Raster, RasterError};
use crate::domain::image::Frame;

use super::ui;

/// The families of Excalidraw, by their folder in the bundle, and the names an
/// SVG gives them (`font-family`, lower case). Helvetica is drawn in Liberation
/// Sans, its metric twin, as Excalidraw exports it.
const FAMILIES: &[(&str, &[&str])] = &[
    ("Excalifont", &["excalifont"]),
    ("Virgil", &["virgil"]),
    ("Cascadia", &["cascadia", "cascadia code", "cascadia mono"]),
    ("Nunito", &["nunito"]),
    ("Lilita", &["lilita one", "lilita"]),
    ("ComicShanns", &["comic shanns"]),
    (
        "Liberation",
        &["liberation sans", "liberation", "helvetica"],
    ),
    ("Assistant", &["assistant"]),
];

/// A file of a family, as an SVG inlines it.
struct WebFont {
    woff2: &'static [u8],
    /// The characters it covers, as CSS writes them (`U+20-7E,U+A0`).
    unicode_range: String,
}

/// The fonts of the rasterizer, loaded once for the process.
struct Fonts {
    db: Arc<Database>,
    /// The faces of each family of Excalidraw, by the names an SVG gives it:
    /// the face that covers the Latin alphabet first.
    by_name: HashMap<&'static str, Arc<Vec<ID>>>,
    /// The files of each family of Excalidraw, by the names an SVG gives it.
    web: HashMap<&'static str, Arc<Vec<WebFont>>>,
}

/// The characters `ttf` covers, as a CSS `unicode-range`.
fn unicode_range(ttf: &[u8]) -> String {
    let Ok(font) = skrifa::FontRef::new(ttf) else {
        return String::new();
    };
    let mut codepoints: Vec<u32> = font.charmap().mappings().map(|(c, _)| c).collect();
    codepoints.sort_unstable();
    codepoints.dedup();
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for c in codepoints {
        match ranges.last_mut() {
            Some((_, end)) if *end + 1 == c => *end = c,
            _ => ranges.push((c, c)),
        }
    }
    let mut css = String::new();
    for (start, end) in ranges {
        if !css.is_empty() {
            css.push(',');
        }
        let _ = if start == end {
            write!(css, "U+{start:X}")
        } else {
            write!(css, "U+{start:X}-{end:X}")
        };
    }
    css
}

fn has_char(db: &Database, id: ID, c: char) -> bool {
    db.with_face_data(id, |data, index| {
        skrifa::FontRef::from_index(data, index)
            .ok()
            .map(|font| font.charmap().map(c).is_some())
    })
    .flatten()
    .unwrap_or(false)
}

impl Fonts {
    fn load() -> Self {
        let mut db = Database::new();
        let mut faces: HashMap<&str, Vec<ID>> = HashMap::new();
        let mut files: HashMap<&str, Vec<WebFont>> = HashMap::new();
        for (path, woff2) in ui::fonts() {
            let Some(folder) = path.split('/').nth(1) else {
                continue;
            };
            let Some((folder, _)) = FAMILIES.iter().find(|(f, _)| *f == folder) else {
                continue;
            };
            match wuff::decompress_woff2(woff2) {
                Ok(ttf) => {
                    files.entry(folder).or_default().push(WebFont {
                        woff2,
                        unicode_range: unicode_range(&ttf),
                    });
                    let ids = db.load_font_source(Source::Binary(Arc::new(ttf)));
                    faces.entry(folder).or_default().extend(ids);
                }
                Err(error) => eprintln!("canvas: cannot decode the font {path}: {error:?}"),
            }
        }
        // Generic families (`serif`, `sans-serif`) in Liberation Sans when the
        // system has none.
        if let Some(name) = faces
            .get("Liberation")
            .and_then(|ids| ids.first())
            .and_then(|id| db.face(*id))
            .and_then(|face| face.families.first())
            .map(|(name, _)| name.clone())
        {
            db.set_serif_family(name.clone());
            db.set_sans_serif_family(name);
        }
        db.load_system_fonts();
        let mut by_name = HashMap::new();
        let mut web = HashMap::new();
        for (folder, names) in FAMILIES {
            if let Some(files) = files.remove(folder) {
                let files = Arc::new(files);
                for name in *names {
                    web.insert(*name, files.clone());
                }
            }
            let Some(ids) = faces.remove(folder) else {
                continue;
            };
            let (mut latin, rest): (Vec<ID>, Vec<ID>) =
                ids.into_iter().partition(|id| has_char(&db, *id, 'a'));
            latin.extend(rest);
            let ids = Arc::new(latin);
            for name in *names {
                by_name.insert(*name, ids.clone());
            }
        }
        Self {
            db: Arc::new(db),
            by_name,
            web,
        }
    }

    fn get() -> &'static Self {
        static FONTS: OnceLock<Fonts> = OnceLock::new();
        FONTS.get_or_init(Self::load)
    }

    /// The faces of the family of Excalidraw `name` names.
    fn family(&self, name: &str) -> Option<&Arc<Vec<ID>>> {
        self.by_name.get(name.trim().to_lowercase().as_str())
    }

    /// The family of Excalidraw the face `id` belongs to.
    fn family_of(&self, id: ID) -> Option<&Arc<Vec<ID>>> {
        self.by_name.values().find(|ids| ids.contains(&id))
    }

    /// `svg` with the fonts of Excalidraw its texts name, inlined.
    fn standalone(&self, svg: &str) -> String {
        let mut families: Vec<&str> = Vec::new();
        for attribute in svg.split("font-family=\"").skip(1) {
            let first = attribute
                .split(['"', ','])
                .next()
                .unwrap_or_default()
                .trim();
            if !first.is_empty() && !families.contains(&first) {
                families.push(first);
            }
        }
        let mut style = String::new();
        for family in families {
            let Some(files) = self.web.get(family.to_lowercase().as_str()) else {
                continue;
            };
            for file in files.iter() {
                let _ = write!(
                    style,
                    "@font-face{{font-family:\"{family}\";src:url(data:font/woff2;base64,{}) format(\"woff2\");unicode-range:{};}}",
                    base64::engine::general_purpose::STANDARD.encode(file.woff2),
                    file.unicode_range
                );
            }
        }
        // Right after the opening tag: a `<style>` anywhere in the SVG applies.
        match (
            style.is_empty(),
            svg.find("<svg")
                .and_then(|at| svg[at..].find('>').map(|end| at + end + 1)),
        ) {
            (false, Some(at)) => format!(
                "{}<defs><style class=\"style-fonts\">{style}</style></defs>{}",
                &svg[..at],
                &svg[at..]
            ),
            _ => svg.to_string(),
        }
    }

    /// The face for a `font-family`: the first family of Excalidraw it names,
    /// else what the system has.
    fn resolver(&'static self) -> FontResolver<'static> {
        let select_font = FontResolver::default_font_selector();
        let select_fallback = FontResolver::default_fallback_selector();
        FontResolver {
            select_font: Box::new(move |font, db| {
                font.families()
                    .iter()
                    .find_map(|family| match family {
                        usvg::FontFamily::Named(name) => self.family(name),
                        _ => None,
                    })
                    .and_then(|ids| ids.first().copied())
                    .or_else(|| select_font(font, db))
            }),
            select_fallback: Box::new(move |c, used, db| {
                used.first()
                    .and_then(|base| self.family_of(*base))
                    .and_then(|ids| {
                        ids.iter()
                            .copied()
                            .find(|id| !used.contains(id) && has_char(db, *id, c))
                    })
                    .or_else(|| select_fallback(c, used, db))
            }),
        }
    }
}

/// The rasterizer: `resvg`, with Excalidraw's fonts.
#[derive(Debug, Default, Clone, Copy)]
pub struct Resvg;

impl Resvg {
    fn tree(&self, svg: &str) -> Result<usvg::Tree, RasterError> {
        let fonts = Fonts::get();
        let options = usvg::Options {
            fontdb: fonts.db.clone(),
            font_resolver: fonts.resolver(),
            image_href_resolver: ImageHrefResolver {
                resolve_data: ImageHrefResolver::default_data_resolver(),
                resolve_string: Box::new(|_, _| None),
            },
            ..usvg::Options::default()
        };
        usvg::Tree::from_str(svg, &options)
            .map_err(|e| RasterError(format!("the SVG cannot be read: {e}")))
    }
}

impl Raster for Resvg {
    fn standalone(&self, svg: &str) -> String {
        Fonts::get().standalone(svg)
    }

    fn size(&self, svg: &str) -> Result<(f64, f64), RasterError> {
        let size = self.tree(svg)?.size();
        Ok((f64::from(size.width()), f64::from(size.height())))
    }

    fn png(&self, svg: &str, origin: (f64, f64), frame: &Frame) -> Result<Vec<u8>, RasterError> {
        let tree = self.tree(svg)?;
        let (width, height) = frame.pixels();
        let mut pixmap = Pixmap::new(width, height)
            .ok_or_else(|| RasterError(format!("no image of {width}x{height} pixels")))?;
        pixmap.fill(color(&frame.background));
        // A point of the SVG lies at `origin` + itself in the Canvas, and a
        // point of the Canvas at (itself - the area's corner) * scale in pixels.
        let scale = frame.scale as f32;
        let transform = Transform::from_scale(scale, scale).pre_translate(
            (origin.0 - frame.area.x) as f32,
            (origin.1 - frame.area.y) as f32,
        );
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        pixmap
            .encode_png()
            .map_err(|e| RasterError(format!("the PNG cannot be written: {e}")))
    }
}

/// A background as Excalidraw writes it (`#rgb`, `#rrggbb`, `#rrggbbaa`,
/// `transparent`); white otherwise.
fn color(css: &str) -> Color {
    let css = css.trim();
    if css.eq_ignore_ascii_case("transparent") {
        return Color::TRANSPARENT;
    }
    let hex = css.strip_prefix('#').unwrap_or_default();
    let digit = |i: usize, len: usize| u8::from_str_radix(hex.get(i..i + len)?, 16).ok();
    let rgba = match hex.len() {
        3 => (|| {
            let d = |i| digit(i, 1).map(|v| v * 17);
            Some((d(0)?, d(1)?, d(2)?, 255))
        })(),
        6 | 8 => (|| {
            let a = if hex.len() == 8 { digit(6, 2)? } else { 255 };
            Some((digit(0, 2)?, digit(2, 2)?, digit(4, 2)?, a))
        })(),
        _ => None,
    };
    rgba.map_or(Color::WHITE, |(r, g, b, a)| Color::from_rgba8(r, g, b, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excalidraw_families_are_drawn_in_their_fonts() {
        let fonts = Fonts::get();
        for (folder, names) in FAMILIES {
            let ids = fonts
                .family(names[0])
                .unwrap_or_else(|| panic!("no font for {folder}"));
            assert!(has_char(&fonts.db, ids[0], 'a'), "{folder} covers Latin");
        }
        assert_eq!(fonts.family(" Helvetica"), fonts.family("Liberation Sans"));
        assert!(fonts.family("Comic Sans MS").is_none());
    }

    #[test]
    fn an_svg_file_carries_the_fonts_its_texts_name() {
        let svg = r#"<svg width="10" height="10"><text font-family="Excalifont, Xiaolai">a</text><text font-family="Cascadia, Segoe UI Emoji">b</text><text font-family="Comic Sans MS">c</text></svg>"#;
        let standalone = Fonts::get().standalone(svg);
        assert!(standalone.starts_with(r#"<svg width="10" height="10"><defs><style class="style-fonts">@font-face{font-family:"Excalifont";src:url(data:font/woff2;base64,"#));
        assert!(standalone.contains(r#"@font-face{font-family:"Cascadia";"#));
        assert!(!standalone.contains("Comic Sans MS\";"));
        assert!(standalone.contains("unicode-range:U+"));
        assert!(standalone.ends_with(r#"</style></defs><text font-family="Excalifont, Xiaolai">a</text><text font-family="Cascadia, Segoe UI Emoji">b</text><text font-family="Comic Sans MS">c</text></svg>"#));
        // Without a text in a font of Excalidraw: as it is.
        assert_eq!(Fonts::get().standalone("<svg/>"), "<svg/>");
    }

    #[test]
    fn a_font_covers_its_characters_in_ranges() {
        let fonts = Fonts::get();
        let excalifont = &fonts.web["excalifont"];
        assert!(excalifont.len() > 1, "split by Unicode range");
        assert!(excalifont
            .iter()
            .any(|f| f.unicode_range.contains("U+20-") || f.unicode_range.starts_with("U+20")));
    }

    #[test]
    fn a_background_is_read_as_excalidraw_writes_it() {
        assert_eq!(color("#fff9db"), Color::from_rgba8(0xff, 0xf9, 0xdb, 255));
        assert_eq!(color("#000"), Color::from_rgba8(0, 0, 0, 255));
        assert_eq!(
            color("#11223380"),
            Color::from_rgba8(0x11, 0x22, 0x33, 0x80)
        );
        assert_eq!(color("transparent"), Color::TRANSPARENT);
        assert_eq!(color("papayawhip"), Color::WHITE);
    }
}
