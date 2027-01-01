//! Crop Selection to Frame (`crop.toFilmFrames`): Crop to Frame on several photos, each on its own scan, one undo step.
//! Frames of a roll scanned in one holder sit alike on their scans, so an edge found far off the
//! others' is moved to where the roll has it ([`agree`]).

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use lightcraft_develop::DevelopSettings;
use lightcraft_geom::{CropGeometry, Orientation, Rect};
use lightcraft_raster::Rgb32f;
use serde_json::{Value, json};

use super::negative::{
    FrameAsk, FrameFound, SCAN, Unchanged, not_measured_json, photos_param, read_batches, reason, refuse_during_drag, try_measure_scan,
};
use super::{CommandSpec, bad, cmd, has_selection};
use crate::media::FrameRead;
use crate::{PhotoId, Result, Session};

const COMMAND: &str = "crop.toFilmFrames";

/// The command in three parts, for a worker thread, as [`super::negative::ConvertPlan`]: this plans (the session),
/// [`FramesPlan::run`] reads (no session), [`FramesRun::apply`] writes.
pub struct FramesPlan {
    ask: FrameAsk,
    /// The photos to crop.
    before: Vec<(PhotoId, Arc<DevelopSettings>)>,
    /// The photos that have a crop already, the user's or an earlier one: left alone.
    cropped_already: Vec<PhotoId>,
    reads: Vec<FrameRead>,
    unchanged: Unchanged,
}

/// What [`FramesPlan::run`] found.
pub struct FramesRun {
    plan: FramesPlan,
    found: Vec<(PhotoId, FrameFound)>,
    failed: Vec<(PhotoId, String)>,
    agreed: Vec<PhotoId>,
    learned: Vec<crate::media::LearnedFacts>,
}

impl FramesPlan {
    pub fn new(s: &mut Session, p: &Value) -> Result<FramesPlan> {
        let c = COMMAND;
        let ask = FrameAsk::parse(p, c)?;
        // the photos the call names (`photos`, else `ids`, else `id`), else the selection
        let named = |k: &str| p.get(k).filter(|v| !v.is_null()).cloned();
        let ids = match (named("photos"), named("ids"), named("id")) {
            (Some(v), ..) | (None, Some(v), _) => photos_param(s, &json!({"photos": v}), c)?,
            (None, None, Some(v)) => photos_param(s, &json!({"photos": [v]}), c)?,
            _ => s.selected(),
        };
        if ids.is_empty() {
            return Err(bad(c, "no photos selected"));
        }
        refuse_during_drag(s, &ids, c)?;
        let all: Vec<_> = ids.iter().filter_map(|id| s.develop_of(*id).map(|d| (*id, d))).collect();
        let (before, cropped): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, d)| d.crop.geometry == CropGeometry::default());
        if before.is_empty() {
            return Err(bad(c, "every selected photo has a crop already: reset the crop of the ones to crop again"));
        }
        let wanted: Vec<_> = before.iter().map(|(id, d)| (*id, Some(d.clone()))).collect();
        let reads = s.frame_reads(&wanted, SCAN);
        let unchanged = Unchanged::of(s, before.clone());
        Ok(FramesPlan { ask, before, cropped_already: cropped.into_iter().map(|(id, _)| id).collect(), reads, unchanged })
    }

    /// How many frames [`FramesPlan::run`] reads.
    pub fn frames(&self) -> usize {
        self.reads.len()
    }

    /// Finds each photo's frame on its own scan, `progress(done, total)` after each, then compares them. `None` when
    /// `cancel` was set: nothing is left to apply.
    pub fn run(self, cancel: &AtomicBool, progress: &(dyn Fn(u64, u64) + Sync)) -> Option<FramesRun> {
        let (mut found, mut failed) = (Vec::new(), Vec::new());
        let before = &self.before;
        let learned = read_batches(
            &self.reads,
            cancel,
            progress,
            |i, src, raw| self.ask.crop(src, raw, &before[i].1, COMMAND).map_err(reason),
            |i, got| match got.and_then(|f| f) {
                Ok(f) => found.push((before[i].0, f)),
                Err(why) => failed.push((before[i].0, why)),
            },
        )?;
        let mut agreed = Vec::new();
        for (i, rect) in agree(&found) {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return None;
            }
            let Some((id, f)) = found.get_mut(i) else { continue };
            // (the few frames that move are read again: a selection's scans are not all held)
            let Some(read) = self.reads.iter().find(|r| r.id == *id) else { continue };
            let Ok(source) = read.load() else { continue };
            if move_to(&source.image, read.is_raw(&source), f, rect) {
                agreed.push(*id);
            }
        }
        Some(FramesRun { plan: self, found, failed, agreed, learned })
    }
}

impl FramesRun {
    /// Writes the crops as one undo step, or changes nothing and says so when no frame was found, or the library, the
    /// history or a photo's settings moved since the plan.
    pub fn apply(self, s: &mut Session) -> Result<Value> {
        let c = COMMAND;
        let FramesRun { plan, found, failed, agreed, learned } = self;
        plan.unchanged.check(s, c)?;
        s.learn_from_reads(&learned);
        if found.is_empty() {
            let why = failed.first().map(|(_, w)| format!(": {w}")).unwrap_or_default();
            return Err(bad(c, format!("no frame found on any of the selected photos{why}")));
        }
        let (mut cropped, mut not_measured, mut ops) = (Vec::new(), Vec::new(), Vec::new());
        for (id, f) in found {
            let mut v = f.json();
            v["id"] = json!(id.0);
            if let Some(why) = v.get("notMeasured").and_then(Value::as_str) {
                not_measured.push((id, why.to_string()));
            }
            cropped.push(v);
            ops.extend(s.develop_op(id, f.settings, "Crop to Frame"));
        }
        if !ops.is_empty() {
            s.commit("Crop to Frame", lightcraft_catalog::Op::Batch { ops })?;
        }
        let ids = |v: &[PhotoId]| v.iter().map(|id| id.0).collect::<Vec<_>>();
        Ok(json!({
            "cropped": cropped,
            "croppedAlready": ids(&plan.cropped_already),
            "failed": not_measured_json(&failed),
            "notMeasured": not_measured_json(&not_measured),
            "agreed": ids(&agreed),
        }))
    }
}

/// The fewest frames of one orientation that are compared.
const AGREE_MIN: usize = 4;
/// An edge farther than this from the roll's (normalized) is off.
const AGREE_OFF: f64 = 0.05;
/// The share of the frames whose edge must lie that close to the median for the roll to have a place for it.
const AGREE_SHARE: f64 = 0.75;
/// How close the frame's other three edges must lie to the roll's. A frame of another film, format or holder misses on
/// more than one edge and keeps its own crop.
const AGREE_FITS: f64 = 0.02;

fn edges(r: Rect) -> [f64; 4] {
    [r.x0, r.y0, r.x1, r.y1]
}

/// The frames with one edge far off the roll's (a dark scene taken for rebate, a beam for the frame's edge) and three on
/// it, by index, each with that edge moved to the roll's. Per orientation, among the converted negatives.
fn agree(found: &[(PhotoId, FrameFound)]) -> Vec<(usize, Rect)> {
    let mut groups: Vec<(Orientation, Vec<(usize, [f64; 4])>)> = Vec::new();
    for (i, (_, f)) in found.iter().enumerate().filter(|(_, (_, f))| lightcraft_pipeline::negative::enabled(&f.settings)) {
        let e = edges(f.settings.crop.geometry.rect);
        let o = f.settings.orientation;
        match groups.iter_mut().find(|(g, _)| *g == o) {
            Some((_, v)) => v.push((i, e)),
            None => groups.push((o, vec![(i, e)])),
        }
    }
    let mut moved = Vec::new();
    for (_, members) in groups.iter().filter(|(_, m)| m.len() >= AGREE_MIN) {
        let mut roll = [0.0; 4];
        let mut settled = [false; 4];
        for (k, (place, settled)) in roll.iter_mut().zip(&mut settled).enumerate() {
            let mut v: Vec<f64> = members.iter().map(|(_, e)| e[k]).collect();
            v.sort_by(f64::total_cmp);
            *place = v.get(v.len() / 2).copied().unwrap_or(0.0);
            let close = v.iter().filter(|e| (**e - *place).abs() <= AGREE_OFF).count();
            *settled = close as f64 >= AGREE_SHARE * members.len() as f64;
        }
        for (i, e) in members {
            let off = |k: usize| (e[k] - roll[k]).abs();
            let fits = (0..4).filter(|k| settled[*k] && off(*k) <= AGREE_FITS).count();
            if fits == 3
                && let Some(k) = (0..4).find(|k| settled[*k] && off(*k) > AGREE_OFF)
            {
                let mut e = *e;
                e[k] = roll[k];
                moved.push((*i, Rect::new(e[0], e[1], e[2], e[3])));
            }
        }
    }
    moved.sort_by_key(|(i, _)| *i);
    moved
}

/// Moves `f`'s crop to `rect` and measures it there. `false`, with `f` as it was, when that takes in blank film or can't be
/// measured.
fn move_to(src: &Rgb32f, raw: bool, f: &mut FrameFound, rect: Rect) -> bool {
    let own = f.settings.crop.geometry;
    let mut d = f.settings.clone();
    let o = d.orientation.swaps_axes();
    let (w, h) = if o { (src.height as f64, src.width as f64) } else { (src.width as f64, src.height as f64) };
    d.crop.geometry = CropGeometry { rect, angle: own.angle }.constrained(w, h);
    if widens_onto_blank(src, &d, own.rect) {
        return false;
    }
    let Ok(Ok(m)) = try_measure_scan(src, raw, &d, d.negative.measure_border, d.negative.measure_neutral, COMMAND) else { return false };
    d.negative.measured = Some(m);
    f.settings = d;
    f.report["measured"] = json!(true);
    if let Some(o) = f.report.as_object_mut() {
        o.remove("notMeasured");
    }
    true
}

/// A strip of film this even (natural log of luminance, 10 % to 90 %) has no picture on it: the base, or the fogged leader
/// past a roll's last frame (about 0.4 on a camera scan; the darkest scene beside it, thin trees on a black and white
/// negative, 0.8).
const BLANK_SPREAD: f32 = 0.5;
/// The thinnest strip (normalized) that is read.
const BLANK_STRIP_MIN: f64 = 0.005;

/// The crop of `d` reaches past `own`, the frame's own crop, onto blank film: a half-exposed last frame ends where its
/// picture ends, whatever the other frames' edges.
fn widens_onto_blank(src: &Rgb32f, d: &DevelopSettings, own: Rect) -> bool {
    let g = d.crop.geometry;
    let n = g.rect;
    let strips = [
        Rect::new(n.x0, n.y0, own.x0, n.y1),
        Rect::new(n.x0, n.y0, n.x1, own.y0),
        Rect::new(own.x1, n.y0, n.x1, n.y1),
        Rect::new(n.x0, own.y1, n.x1, n.y1),
    ];
    let wide = |r: &Rect| r.x1 - r.x0 >= BLANK_STRIP_MIN && r.y1 - r.y0 >= BLANK_STRIP_MIN;
    strips.into_iter().filter(wide).any(|r| {
        let mut strip = d.clone();
        strip.crop.geometry = CropGeometry { rect: r, angle: g.angle };
        let Ok(px) = super::negative::frame_scan(src, &strip, 0.0, COMMAND) else { return false };
        let luma = |p: &[f32; 3]| ((0.2627 * p[0] + 0.678 * p[1] + 0.0593 * p[2]).max(0.0) + 1e-4).ln();
        let mut v: Vec<f32> = px.data.iter().map(luma).filter(|v| v.is_finite()).collect();
        if v.len() < 50 {
            return false;
        }
        v.sort_by(f32::total_cmp);
        let q = |f: f64| v.get(((v.len() - 1) as f64 * f) as usize).copied().unwrap_or(0.0);
        q(0.9) - q(0.1) < BLANK_SPREAD
    })
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        explicit_targets: true,
        ..cmd!(
            "crop.toFilmFrames",
            "Crop Selection to Frame",
            [],
            None,
            "{photos?: [photo ids] (or `ids`, or one `id`; default: the selection), margin?, method?, format?: as for crop.toFilmFrame} — Crop to Frame on each photo's own scan, in one undo step. A photo that has a crop already is left alone (`croppedAlready`), one with no clear frame too (`failed`). With at least 4 converted frames of one orientation, a crop edge far off the others' moves to where they have it, when the frame's other three edges fit theirs (`agreed`). An error while a slider drag is in progress on one of the photos (end or cancel it first), when every photo has a crop, and when no photo has a clear frame; nothing changes then → {cropped: [{id, …as crop.toFilmFrame}], croppedAlready: [ids], failed: [{id, reason}], notMeasured: [{id, reason}], agreed: [ids]}",
            has_selection,
            |s, p| {
                let never = AtomicBool::new(false);
                FramesPlan::new(s, p)?.run(&never, &|_, _| {}).ok_or_else(|| bad(COMMAND, "stopped"))?.apply(s)
            }
        )
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(r: [f64; 4]) -> FrameFound {
        let mut settings = DevelopSettings::default();
        settings.crop.geometry = CropGeometry { rect: Rect::new(r[0], r[1], r[2], r[3]), angle: 0.0 };
        settings.negative.enabled = true;
        FrameFound { settings, report: json!({}) }
    }

    fn found(frames: &[[f64; 4]]) -> Vec<(PhotoId, FrameFound)> {
        frames.iter().enumerate().map(|(i, r)| (PhotoId(i as u64 + 1), frame(*r))).collect()
    }

    const ROLL: [[f64; 4]; 5] =
        [[0.01, 0.01, 0.99, 0.96], [0.012, 0.01, 0.99, 0.965], [0.01, 0.2, 0.99, 0.96], [0.015, 0.012, 0.985, 0.96], [0.01, 0.01, 0.99, 0.955]];

    #[test]
    fn one_edge_far_off_moves_to_the_rolls() {
        let moved = agree(&found(&ROLL));
        let [(2, r)] = moved.as_slice() else { panic!("{moved:?}") };
        assert!((r.y0 - 0.01).abs() < 0.01 && r.y1 == ROLL[2][3], "only the edge that is off: {r:?}");
        // too few frames, frames that are no negatives, or frames that agree on nothing: nothing moves
        assert!(agree(&found(&ROLL[..3])).is_empty());
        let mut slides = found(&ROLL);
        slides.iter_mut().for_each(|(_, f)| f.settings.negative.enabled = false);
        assert!(agree(&slides).is_empty());
        let mixed = [[0.1, 0.05, 0.9, 0.95], [0.25, 0.2, 0.7, 0.8], [0.0, 0.3, 0.6, 0.99], [0.4, 0.1, 0.95, 0.7], [0.05, 0.45, 0.8, 0.85]];
        assert!(agree(&found(&mixed)).is_empty());
    }

    /// A frame of another film in the selection misses on more than one edge, or on one while the others are not the roll's
    /// either: it keeps its own crop.
    #[test]
    fn a_frame_of_another_film_keeps_its_crop() {
        for stranger in [[0.2, 0.2, 0.8, 0.8], [0.01, 0.2, 0.99, 0.8], [0.05, 0.05, 0.95, 0.8]] {
            let mut frames = ROLL.to_vec();
            frames[2] = stranger;
            assert!(agree(&found(&frames)).is_empty(), "{stranger:?}");
        }
    }

    /// A half-exposed last frame ends with its picture: the roll's edge past it, on blank film, is refused.
    #[test]
    fn a_crop_never_moves_onto_blank_film() {
        let scan = Rgb32f::from_fn(600, 400, |x, y| {
            if x >= 420 {
                return [0.08, 0.07, 0.06];
            }
            let t = (0.3 + 0.25 * ((x as f32 / 13.0).sin() * (y as f32 / 9.0).cos()).abs()) * 0.5;
            [t, 0.8 * t, 0.6 * t]
        });
        let mut last = frame([0.05, 0.05, 0.7, 0.95]);
        assert!(!move_to(&scan, false, &mut last, Rect::new(0.05, 0.05, 0.95, 0.95)));
        assert_eq!(last.settings, frame([0.05, 0.05, 0.7, 0.95]).settings);
        let mut dark = frame([0.05, 0.05, 0.5, 0.95]);
        assert!(move_to(&scan, false, &mut dark, Rect::new(0.05, 0.05, 0.68, 0.95)), "onto picture it moves");
        assert!(dark.settings.negative.measured.is_some(), "measured in the new crop");
        assert_eq!(dark.settings.crop.geometry.rect.x1, 0.68);
    }
}
