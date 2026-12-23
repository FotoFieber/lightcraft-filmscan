//! Crop to Frame's Camera scan method (`crop.toFilmFrame` with `method: camera`): the frame
//! [`lightcraft_pipeline::negative_frame`] finds on a camera scan, and the film base its rebate shows.

use lightcraft_develop::{DevelopSettings, NegativeMeasurement};
use lightcraft_geom::{CropGeometry, MIN_CROP_FRACTION};
use lightcraft_pipeline::negative::film::Format;
use lightcraft_pipeline::negative_frame::{self, Frame};
use lightcraft_raster::Rgb32f;
use serde_json::json;

use super::bad;
use super::negative::{FrameFound, try_measure_scan};
use crate::Result;

/// The name of the method, in the command and in its result.
pub(super) const METHOD: &str = "camera";

/// The picture's length along the film over its height across it.
fn ratio(f: Format) -> f64 {
    match f {
        Format::Mm35 => 36.0 / 24.0,
        Format::Half => 18.0 / 24.0,
        Format::Pano => 65.0 / 24.0,
        Format::F645 => 41.5 / 56.0,
        Format::F66 => 1.0,
        Format::F67 => 69.5 / 56.0,
        Format::F68 => 77.0 / 56.0,
        Format::F69 => 84.0 / 56.0,
    }
}

/// `before` cropped to the frame found on its scan, inset by `margin` (a share of the shorter side), and with the
/// conversion on measured there. With the conversion off the scan is read as a slide.
pub(super) fn crop(src: &Rgb32f, before: &DevelopSettings, margin: f64, format: Option<Format>, c: &str) -> Result<FrameFound> {
    let mut d = before.clone();
    let o = src.oriented(d.orientation);
    let (w, h) = (o.width as f64, o.height as f64);
    let converts = lightcraft_pipeline::negative::enabled(&d);
    // a slide's rebate is dark and a negative's bright: the conversion's switch says which one this scan is
    let film = if converts { "negative" } else { "slide" };
    let found = if converts { negative_frame::detect(&o, format.map(ratio)) } else { negative_frame::detect_slide(&o, format.map(ratio)) };
    let frame: Frame = found.map_err(|e| {
        let hint = if converts { "" } else { "; Convert Negative is off, so the scan was read as a slide" };
        bad(c, format!("{e} (method tried: {METHOD}{hint})"))
    })?;
    let rect = frame.crop(margin, w, h);
    if (rect.width() * w).min(rect.height() * h) < MIN_CROP_FRACTION * w.min(h) {
        return Err(bad(c, format!("the margin leaves no frame (method tried: {METHOD})")));
    }
    let angle = (frame.angle * 100.0).round() / 100.0;
    let geometry = CropGeometry { rect, angle }.constrained(w, h);
    d.crop.geometry = geometry;
    let mut report = json!({ "measured": false, "method": METHOD, "film": film });
    let base = frame.base.filter(|_| converts);
    if let Some(base) = base {
        report["base"] = json!(base);
    }
    if converts {
        // A crop that can't be measured keeps the frame found, with the preset's levels, as for the other methods.
        match measured(src, &d, base, c)? {
            Ok(m) => {
                d.negative.measured = Some(m);
                report["measured"] = json!(true);
            }
            Err(why) => {
                d.negative.measured = None;
                report["notMeasured"] = json!(why);
            }
        }
    }
    Ok(FrameFound { settings: d, base, comparable: converts, report })
}

/// The measurement of `d`'s crop. A film base seen on the rebate replaces the measured one, which is only the brightest
/// film inside the crop.
pub(super) fn measured(
    src: &Rgb32f,
    d: &DevelopSettings,
    base: Option<[f64; 3]>,
    c: &str,
) -> Result<std::result::Result<NegativeMeasurement, String>> {
    let found = try_measure_scan(src, d, d.negative.measure_border, d.negative.measure_neutral, c)?;
    Ok(found.map(|m| match base {
        Some(base) => NegativeMeasurement { base, black: base, ..m },
        None => m,
    }))
}
