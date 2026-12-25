//! Even Out Exposure (`develop.negativeExposure`): after Measure Selection as a Roll the frames of a roll share their
//! levels, so a frame exposed or lit unlike the others comes out too bright or too dark. This moves the conversion's
//! Exposure slider of those frames ([`stops`]) and nothing else.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use lightcraft_develop::DevelopSettings;
use lightcraft_raster::Rgb32f;
use serde_json::{Value, json};

use super::negative::{SCAN, Unchanged, frame_scan, not_measured_json, photos_param, read_batches, reason, refuse_during_drag};
use super::{CommandSpec, bad, cmd, has_selection};
use crate::media::FrameRead;
use crate::{PhotoId, Result, Session};

const COMMAND: &str = "develop.negativeExposure";

/// The command in three parts, for a worker thread, as [`super::negative::ConvertPlan`]: this plans (the session),
/// [`ExposurePlan::run`] reads (no session), [`ExposureRun::apply`] writes.
pub struct ExposurePlan {
    /// The converted photos whose Exposure is at 0.
    before: Vec<(PhotoId, Arc<DevelopSettings>)>,
    /// The converted photos whose Exposure was moved already, by the user or by this command: left alone.
    kept: Vec<PhotoId>,
    not_converted: Vec<PhotoId>,
    reads: Vec<FrameRead>,
    unchanged: Unchanged,
}

/// What [`ExposurePlan::run`] found.
pub struct ExposureRun {
    plan: ExposurePlan,
    found: Vec<(PhotoId, f64)>,
    failed: Vec<(PhotoId, String)>,
    learned: Vec<(PhotoId, lightcraft_pipeline::SourceInfo)>,
}

impl ExposurePlan {
    pub fn new(s: &mut Session, p: &Value) -> Result<ExposurePlan> {
        let c = COMMAND;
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
        let (converted, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, d)| lightcraft_pipeline::negative::enabled(d));
        if converted.is_empty() {
            return Err(bad(c, "none of the selected photos is a converted negative"));
        }
        let (before, kept): (Vec<_>, Vec<_>) = converted.into_iter().partition(|(_, d)| d.negative.exposure == 0.0);
        if before.is_empty() {
            return Err(bad(c, "the Exposure of every selected negative was moved already: reset it on the ones to even out again"));
        }
        let wanted: Vec<_> = before.iter().map(|(id, d)| (*id, Some(d.clone()))).collect();
        let reads = s.frame_reads(&wanted, SCAN);
        let unchanged = Unchanged::of(s, before.clone());
        let ids = |v: Vec<(PhotoId, _)>| v.into_iter().map(|(id, _)| id).collect();
        Ok(ExposurePlan { before, kept: ids(kept), not_converted: ids(others), reads, unchanged })
    }

    /// How many frames [`ExposurePlan::run`] reads.
    pub fn frames(&self) -> usize {
        self.reads.len()
    }

    /// Reads each frame inside its crop and converts it, `progress(done, total)` after each. `None` when `cancel` was
    /// set: nothing is left to apply.
    pub fn run(self, cancel: &AtomicBool, progress: &(dyn Fn(u64, u64) + Sync)) -> Option<ExposureRun> {
        let (mut found, mut failed) = (Vec::new(), Vec::new());
        let before = &self.before;
        let learned = read_batches(
            &self.reads,
            cancel,
            progress,
            |i, src| {
                let d = &before[i].1;
                let framed = frame_scan(src, d, d.negative.measure_border, COMMAND).map_err(reason)?;
                lightness(&framed, d).map(stops).ok_or_else(|| "the crop has no pixels to read".to_string())
            },
            |i, got| match got.and_then(|f| f) {
                Ok(e) => found.push((before[i].0, e)),
                Err(why) => failed.push((before[i].0, why)),
            },
        )?;
        Some(ExposureRun { plan: self, found, failed, learned })
    }
}

impl ExposureRun {
    /// Writes the exposures as one undo step, or changes nothing and says so when the library, the history or a photo's
    /// settings moved since the plan.
    pub fn apply(self, s: &mut Session) -> Result<Value> {
        let c = COMMAND;
        let ExposureRun { plan, found, failed, learned } = self;
        plan.unchanged.check(s, c)?;
        s.learn_from_reads(&learned);
        if found.is_empty() {
            let why = failed.first().map(|(_, w)| format!(": {w}")).unwrap_or_default();
            return Err(bad(c, format!("none of the selected photos could be read{why}")));
        }
        let (mut changed, mut fine, mut ops) = (Vec::new(), Vec::new(), Vec::new());
        for (id, exposure) in found {
            let Some((_, d)) = plan.before.iter().find(|(b, _)| *b == id).filter(|_| exposure != 0.0) else {
                fine.push(id.0);
                continue;
            };
            let mut next = (**d).clone();
            next.negative.exposure = exposure;
            changed.push(json!({"id": id.0, "exposure": exposure}));
            ops.extend(s.develop_op(id, next, "Even Out Exposure"));
        }
        if !ops.is_empty() {
            s.commit("Even Out Exposure", lightcraft_catalog::Op::Batch { ops })?;
        }
        let ids = |v: &[PhotoId]| v.iter().map(|id| id.0).collect::<Vec<_>>();
        Ok(json!({
            "changed": changed,
            "fine": fine,
            "kept": ids(&plan.kept),
            "notConverted": ids(&plan.not_converted),
            "failed": not_measured_json(&failed),
        }))
    }
}

/// The most samples read along the longer side: the middle tone of a frame needs no more.
const SAMPLES: usize = 512;

/// How light (CIE L*, 0..100) the middle tone of the converted `framed` is, inside its measurement border. `None` without
/// pixels.
fn lightness(framed: &Rgb32f, d: &DevelopSettings) -> Option<f64> {
    let pixels = lightcraft_pipeline::negative::Pixels::of(d)?;
    let (w, h) = (framed.width, framed.height);
    let inset = |n: usize| (n as f64 * d.negative.measure_border.clamp(0.0, 0.45)) as usize;
    let step = (w.max(h) / SAMPLES).max(1);
    let mut light: Vec<f32> = (inset(h)..h - inset(h))
        .step_by(step)
        .flat_map(|y| (inset(w)..w - inset(w)).step_by(step).map(move |x| y * w + x))
        .filter_map(|i| framed.data.get(i))
        .map(|px| {
            let c = pixels.convert(*px);
            // (the luminance of linear Rec.2020)
            0.2627 * c[0] + 0.678 * c[1] + 0.0593 * c[2]
        })
        .filter(|v| v.is_finite())
        .collect();
    let mid = light.len() / 2;
    if light.is_empty() {
        return None;
    }
    let y = f64::from(*light.select_nth_unstable_by(mid, f32::total_cmp).1).clamp(0.0, 1.0);
    Some(if y > 216.0 / 24389.0 { 116.0 * y.cbrt() - 16.0 } else { y * 24389.0 / 27.0 })
}

/// A frame whose middle tone lies between these (L* of the conversion, before the profile's curve, which makes about 35
/// and 75 of them) is left as it is: scenes differ.
const DARK: f64 = 27.0;
const BRIGHT: f64 = 62.0;
/// The most a dark frame is raised, in stops: more takes the clouds out of a sky, and film left at its base has nothing
/// to raise.
const MOST_UP: f64 = 0.5;
/// The most a bright frame is lowered: more turns a white sky gray.
const MOST_DOWN: f64 = 0.7;
/// L* outside those bounds that takes the whole step.
const FULL_AT: f64 = 20.0;
/// A smaller step than this isn't worth a changed slider.
const LEAST: f64 = 0.05;

/// The Exposure (stops, in hundredths) for a frame whose middle tone has the lightness `l`.
fn stops(l: f64) -> f64 {
    let e = if l > BRIGHT { -MOST_DOWN * ((l - BRIGHT) / FULL_AT).min(1.0) } else { MOST_UP * ((DARK - l) / FULL_AT).clamp(0.0, 1.0) };
    if e.abs() < LEAST { 0.0 } else { (e * 100.0).round() / 100.0 }
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        explicit_targets: true,
        ..cmd!(
            "develop.negativeExposure",
            "Even Out Exposure",
            [],
            None,
            "{photos?: [photo ids] (or `ids`, or one `id`; default: the selection)} — sets the Exposure (`negative.exposure`) of converted negatives that come out much too bright (down to -0.7) or much too dark (up to 0.5) for their middle tone, in one undo step; meant after develop.negativeRoll, which gives a roll one set of levels. Colour and levels stay. A frame in between is left alone (`fine`), one whose Exposure is not 0 too (`kept`), and a photo that is no converted negative (`notConverted`). An error while a slider drag is in progress on one of the photos (end or cancel it first), and when no photo is left to read; nothing changes then → {changed: [{id, exposure}], fine: [ids], kept: [ids], notConverted: [ids], failed: [{id, reason}]}",
            has_selection,
            |s, p| {
                let never = AtomicBool::new(false);
                ExposurePlan::new(s, p)?.run(&never, &|_, _| {}).ok_or_else(|| bad(COMMAND, "stopped"))?.apply(s)
            }
        )
    }]
}
