//! The image of a Canvas (ADR-0011): the SVG a browser exports when it saves
//! a new version of the scene, placed in the Canvas's coordinates by its
//! bounds; what `view` shows of it (all of it, or a zone), and at what scale.
//! Pure geometry: the pixels are the rasterizer's.

use serde::Serialize;

use super::Invalid;

/// The longest side of an image `view` produces, in pixels.
pub const IMAGE_MAX: f64 = 2048.0;

/// The most a whole Canvas is enlarged (a small sketch stays sharp).
pub const VIEW_ZOOM_MAX: f64 = 2.0;

/// The most a zone is enlarged.
pub const ZONE_ZOOM_MAX: f64 = 8.0;

/// The largest SVG a browser sends, in bytes: its images are inlined.
pub const SVG_MAX: usize = 64 * 1024 * 1024;

/// A rectangle in the Canvas's coordinates (Excalidraw's scene coordinates):
/// the bounds of its image, or a zone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    /// `x,y,w,h`, as `--zone` takes it: four finite numbers, a positive width
    /// and height.
    pub fn parse(text: &str) -> Result<Self, Invalid> {
        let usage = || {
            Invalid(format!(
                "a zone is `x,y,w,h` in canvas coordinates (four numbers, w and h above 0), not `{text}`"
            ))
        };
        let numbers = text
            .split(',')
            .map(|n| n.trim().parse::<f64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| usage())?;
        let [x, y, width, height] = numbers.as_slice() else {
            return Err(usage());
        };
        let rect = Self {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
        };
        if !rect.is_finite() || rect.width <= 0.0 || rect.height <= 0.0 {
            return Err(usage());
        }
        Ok(rect)
    }

    fn is_finite(&self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|n| n.is_finite())
    }

    /// Whether the two rectangles share some area.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height
    }

    fn longest(&self) -> f64 {
        self.width.max(self.height)
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{},{},{},{}",
            round(self.x),
            round(self.y),
            round(self.width),
            round(self.height)
        )
    }
}

/// The image of a Canvas as the daemon keeps it: the SVG of one version of
/// its scene, and where it lies in the Canvas.
#[derive(Debug, Clone, PartialEq)]
pub struct Render {
    /// The version of the scene it shows.
    pub scene_version: i64,
    /// Where the SVG lies: its top left corner in the Canvas, its size.
    pub bounds: Rect,
    pub svg: String,
    pub rendered_at: String,
    /// The Actor whose browser sent it.
    pub rendered_by: String,
}

/// `n` to the hundredth, as the API writes coordinates.
pub fn round(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

/// What an image shows: a part of the Canvas (`area`, in its coordinates) at
/// `scale` pixels per unit, over the Canvas's `background`.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub area: Rect,
    pub scale: f64,
    pub background: String,
}

impl Frame {
    /// The whole Canvas, whose image covers `bounds`: as is, enlarged up to
    /// [`VIEW_ZOOM_MAX`], never longer than [`IMAGE_MAX`].
    pub fn whole(bounds: Rect, background: &str) -> Self {
        Self {
            area: bounds,
            scale: (IMAGE_MAX / bounds.longest()).min(VIEW_ZOOM_MAX),
            background: background.to_string(),
        }
    }

    /// The `zone` of a Canvas whose image covers `bounds`, enlarged to
    /// [`IMAGE_MAX`] (up to [`ZONE_ZOOM_MAX`]); refused when it misses the
    /// Canvas. What of the zone lies beyond the bounds is background.
    pub fn zone(zone: Rect, bounds: Rect, background: &str) -> Result<Self, Invalid> {
        if !zone.overlaps(&bounds) {
            return Err(Invalid(format!(
                "the zone {zone} is outside the canvas, whose bounds are {bounds} (x,y,w,h)"
            )));
        }
        Ok(Self {
            area: zone,
            scale: (IMAGE_MAX / zone.longest()).min(ZONE_ZOOM_MAX),
            background: background.to_string(),
        })
    }

    /// The size of the image, in pixels: at least one each way.
    pub fn pixels(&self) -> (u32, u32) {
        let side = |n: f64| ((n * self.scale).round() as u32).max(1);
        (side(self.area.width), side(self.area.height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_zone_is_four_numbers_with_an_area() {
        assert_eq!(
            Rect::parse("-10, 20.5,300,40"),
            Ok(rect(-10.0, 20.5, 300.0, 40.0))
        );
        for wrong in [
            "",
            "1,2,3",
            "1,2,3,4,5",
            "a,b,c,d",
            "0,0,0,10",
            "0,0,10,-1",
            "0,0,inf,1",
        ] {
            assert!(Rect::parse(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_whole_canvas_is_enlarged_up_to_twice_and_never_beyond_the_largest_image() {
        let small = Frame::whole(rect(0.0, 0.0, 400.0, 100.0), "#ffffff");
        assert_eq!(small.scale, 2.0);
        assert_eq!(small.pixels(), (800, 200));
        let large = Frame::whole(rect(-500.0, 0.0, 8192.0, 1024.0), "#ffffff");
        assert_eq!(large.scale, 0.25);
        assert_eq!(large.pixels(), (2048, 256));
    }

    #[test]
    fn a_zone_is_enlarged_and_refused_off_the_canvas() {
        let bounds = rect(0.0, 0.0, 1000.0, 500.0);
        let zone = Frame::zone(rect(100.0, 100.0, 512.0, 256.0), bounds, "#fff").unwrap();
        assert_eq!(zone.scale, 4.0);
        assert_eq!(zone.pixels(), (2048, 1024));
        let tiny = Frame::zone(rect(10.0, 10.0, 20.0, 10.0), bounds, "#fff").unwrap();
        assert_eq!(tiny.scale, ZONE_ZOOM_MAX);
        // Partly beyond the bounds: kept, the rest is background.
        assert!(Frame::zone(rect(900.0, 400.0, 400.0, 400.0), bounds, "#fff").is_ok());
        let error = Frame::zone(rect(2000.0, 0.0, 100.0, 100.0), bounds, "#fff").unwrap_err();
        assert_eq!(
            error.0,
            "the zone 2000,0,100,100 is outside the canvas, whose bounds are 0,0,1000,500 (x,y,w,h)"
        );
    }
}
