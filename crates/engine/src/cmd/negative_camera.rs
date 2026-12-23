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

/// Black over the film base in a measurement whose base is the rebate's. The base is black there; the hair above it, lost
/// in the conversion's precision, tells it from a measurement of the crop, whose black is never brighter than its base.
const REBATE_BLACK: f64 = 1.0 + 1e-9;

/// `m` with the film `base` the rebate showed, which is black too.
fn with_rebate(m: NegativeMeasurement, base: [f64; 3]) -> NegativeMeasurement {
    NegativeMeasurement { base, black: base.map(|b| b * REBATE_BLACK), ..m }
}

/// The film base [`with_rebate`] put into the measurement of `d`.
fn rebate_base(d: &DevelopSettings) -> Option<[f64; 3]> {
    let m = d.negative.measured?;
    m.base.iter().zip(m.black).all(|(base, black)| *base > 0.0 && black > *base).then_some(m.base)
}

/// A film base whose colour differs by more than this ratio from the roll's in a channel, with its brightness set aside,
/// was misread: a roll is one film.
const BASE_TOLERANCE: f64 = 1.15;

/// The film base of each frame of a roll, for a measurement relative to it.
pub(super) struct RollBases(Vec<RollBase>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RollBase {
    pub base: [f64; 3],
    /// Whether the frame's samples count: a frame whose rebate wasn't found may hold the film holder.
    pub samples: bool,
}

impl RollBase {
    /// The roll's measurement, made of shares of the frames' bases, on this frame's.
    pub(super) fn measurement(self, roll: NegativeMeasurement) -> NegativeMeasurement {
        let [r, g, b] = self.base;
        let white = [roll.white[0] * r, roll.white[1] * g, roll.white[2] * b];
        let m = NegativeMeasurement { base: self.base, black: self.base, white, ..roll };
        // (a base the frame's rebate didn't show stays unmarked: measured again, the roll gives it one again)
        if self.samples { with_rebate(m, self.base) } else { m }
    }
}

/// The middle value, `None` for none.
fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}

impl RollBases {
    /// The bases of frames given as settings and the light their scan's exposure let in ([`scan_exposure`]). `None` when
    /// fewer than half of the frames have a base from the rebate: their samples then pool as they are.
    ///
    /// A frame without a base, or with one of another colour, takes the roll's median, brighter or darker as its scan was
    /// exposed. The exposures only count when the bases follow them: they may be the film camera's, written by hand.
    pub(super) fn of(frames: &[(&DevelopSettings, Option<f64>)]) -> Option<RollBases> {
        let own: Vec<_> = frames.iter().map(|(d, _)| rebate_base(d)).collect();
        let known = own.iter().flatten().count();
        if known == 0 || known * 2 < own.len() {
            return None;
        }
        let logs = |light: &[f64], ch: usize| -> Vec<f64> { own.iter().zip(light).filter_map(|(b, l)| b.map(|b| (b[ch] / l).ln())).collect() };
        let spread = |light: &[f64]| {
            let v = logs(light, 1);
            let mid = median(v.clone())?;
            median(v.iter().map(|x| (x - mid).abs()).collect())
        };
        let same = vec![1.0; frames.len()];
        let light = frames.iter().map(|(_, l)| *l).collect::<Option<Vec<f64>>>().filter(|l| spread(l) < spread(&same)).unwrap_or(same);
        let mut roll = [0.0; 3];
        for (ch, r) in roll.iter_mut().enumerate() {
            *r = median(logs(&light, ch))?;
        }
        let colour = |l: [f64; 3]| l.map(|v| v - (l[0] + l[1] + l[2]) / 3.0);
        let misread = |b: [f64; 3]| colour(b.map(f64::ln)).iter().zip(colour(roll)).any(|(a, m)| (a - m).abs() > BASE_TOLERANCE.ln());
        let bases = own.iter().zip(&light).map(|(own, light)| RollBase {
            base: own.filter(|b| !misread(*b)).unwrap_or(roll.map(|r| (r.exp() * light).min(1.0))),
            samples: own.is_some(),
        });
        Some(RollBases(bases.collect()))
    }

    pub(super) fn get(&self, frame: usize) -> Option<RollBase> {
        self.0.get(frame).copied()
    }
}

/// How much light a scan's exposure let in, up to a factor all scans share: time and ISO over the f-number squared.
pub(super) fn scan_exposure(m: &lightcraft_catalog::Meta) -> Option<f64> {
    let f = m.aperture.map(f64::from).filter(|f| *f > 0.0).unwrap_or(1.0);
    let light = m.shutter_seconds()? * f64::from(m.iso.unwrap_or(100)) / (f * f);
    (light.is_finite() && light > 0.0).then_some(light)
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
        Some(base) => with_rebate(m, base),
        None => m,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: [f64; 3] = [0.32, 0.2, 0.1];

    fn frame(base: Option<[f64; 3]>) -> DevelopSettings {
        let mut d = DevelopSettings::default();
        // (a crop whose brightest part is even has its black at its base)
        let of_crop = NegativeMeasurement { base: [0.3; 3], black: [0.3; 3], white: [0.01; 3], balance: [1.0; 3] };
        d.negative.measured = Some(base.map_or(of_crop, |b| with_rebate(of_crop, b)));
        d
    }

    fn bases(frames: &[(Option<[f64; 3]>, f64)]) -> Option<Vec<RollBase>> {
        let d: Vec<_> = frames.iter().map(|(b, light)| (frame(*b), Some(*light))).collect();
        RollBases::of(&d.iter().map(|(d, l)| (d, *l)).collect::<Vec<_>>()).map(|b| b.0)
    }

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a / b - 1.0).abs() < 0.02)
    }

    #[test]
    fn a_frame_without_a_base_or_with_a_misread_one_takes_the_rolls_at_its_own_exposure() {
        let at = |k: f64| FILM.map(|v| v * k);
        let odd = [0.2, 0.2, 0.2];
        let b = bases(&[(Some(at(1.0)), 1.0), (Some(at(1.5)), 1.5), (Some(at(0.7)), 0.7), (None, 2.0), (Some(odd), 0.5)]).unwrap();
        assert_eq!(b[1].base, at(1.5), "a base that fits is the frame's own");
        assert!(close(b[3].base, at(2.0)) && !b[3].samples, "{:?}", b[3]);
        assert!(close(b[4].base, at(0.5)) && b[4].samples, "{:?}", b[4]);
    }

    #[test]
    fn exposures_the_bases_do_not_follow_are_left_out() {
        // the film camera's exposures, written into scans that were all made alike
        let b = bases(&[(Some(FILM), 0.01), (Some(FILM), 1.0), (Some(FILM.map(|v| v * 1.02)), 0.1), (None, 5.0)]).unwrap();
        assert!(close(b[3].base, FILM), "{:?}", b[3]);
    }

    #[test]
    fn a_roll_with_few_bases_has_none_to_go_by() {
        assert!(bases(&[(Some(FILM), 1.0), (None, 1.0), (None, 1.0)]).is_none());
        assert!(bases(&[(None, 1.0)]).is_none());
    }
}
