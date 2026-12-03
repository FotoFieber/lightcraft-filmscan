//! The Film Scan panel (Photo ▸ Film Scan): a scanned film negative as a positive.
//!
//! Simple shows the film preset and six sliders. Advanced adds the film base and a gray point
//! picked from the scan with the selector (the `negBase` / `negGray` canvas tools, which run
//! `develop.negativePick`), the tone profile, white balance, colour look and the tone sliders. The
//! sliders are develop controls (`negative.*`); everything else goes through `develop.negative`.

use egui::{Color32, Sense, vec2};
use lightcraft_catalog::PhotoId;
use lightcraft_pipeline::negative::film::PRESETS;
use lightcraft_pipeline::negative_frame::FORMATS;
use serde_json::{Value, json};

use super::edit::control;
use super::right::header;
use crate::LightcraftApp;
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{divider, register, text_button};

/// The Simple panel's sliders.
const SIMPLE: [&str; 6] = ["negative.exposure", "negative.brightness", "negative.contrast", "negative.temp", "negative.tint", "negative.saturation"];

/// The tone sliders Advanced adds.
const ADVANCED: [&str; 7] =
    ["negative.highlights", "negative.shadows", "negative.whites", "negative.blacks", "negative.fade", "negative.glow", "negative.range"];

/// Menu labels of the tone profiles, colour looks and white-balance presets, by the film model's
/// names.
const TONES: [(&str, &str); 13] = [
    ("lab_standard", "Lab Standard"),
    ("lab_soft", "Lab Soft"),
    ("lab_hard", "Lab Hard"),
    ("lab_highlight_soft", "Lab Highlight Soft"),
    ("lab_highlight_hard", "Lab Highlight Hard"),
    ("lab_shadow_soft", "Lab Shadow Soft"),
    ("lab_shadow_hard", "Lab Shadow Hard"),
    ("linear", "Linear"),
    ("linear_deep", "Linear Deep"),
    ("linear_flat", "Linear Flat"),
    ("cinematic", "Cinematic"),
    ("cinematic_flat", "Cinematic Flat"),
    ("cinematic_rich", "Cinematic Rich"),
];
const LOOKS: [(&str, &str); 5] = [("neutral", "Neutral"), ("lab_warm", "Lab Warm"), ("lab_cool", "Lab Cool"), ("print", "Print"), ("clean", "Clean")];
/// Where Zap! puts the crop: on the picture, a little inside it, or with a little rebate.
pub(crate) const MARGINS: [(&str, &str); 4] =
    [("inside", "Inside the Frame"), ("edge", "To the Edge"), ("border", "With Border"), ("film", "Whole Film")];
/// Zap!'s choice of the sprocket holes, as `develop.negativeZap` takes it.
pub(crate) const SPROCKETS: [(&str, &str); 2] = [("remove", "Remove Sprocket Holes"), ("keep", "Keep Sprocket Holes")];
/// Zap!… on several photos: each measured on its own, or all together as one roll.
pub(crate) const ROLLS: [(&str, &str); 2] = [("single", "Each Photo on Its Own"), ("roll", "As One Roll")];
/// What Zap! straightens by, as `develop.negativeZap` takes it.
pub(crate) const STRAIGHTENS: [(&str, &str); 2] = [("frame", "Level by the Film Edge"), ("scene", "Level by the Scene")];
/// The tooltip of [`STRAIGHTENS`].
pub(crate) const STRAIGHTEN_TIP: &str = "Level the crop by the film's edge, or by the horizon or upright lines in the picture (as Auto Straighten does) when they differ from the film's edge by no more than 1°";
/// What was scanned, as `develop.negativeZap` takes it.
pub(crate) const FILMS: [(&str, &str); 3] = [("negative", "Negative"), ("bw", "B&W Negative"), ("slide", "Slide")];
const WBS: [(&str, &str); 4] = [("as_is", "As Shot"), ("warm", "Warm"), ("cool", "Cool"), ("tungsten_film", "Tungsten Film")];

/// A label of this panel, in its context ([`crate::i18n::NEGATIVE_CONTEXT`]).
fn tr(source: &str) -> &str {
    crate::i18n::tr_ctx(crate::i18n::NEGATIVE_CONTEXT, source)
}

fn padded(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE.inner_margin(egui::Margin { left: 24, right: 22, top: 6, bottom: 6 }).show(ui, add);
}

/// Runs `develop.negative` with `p`, telling the user when it fails.
fn set(app: &mut LightcraftApp, ui: &egui::Ui, p: Value) {
    if let Err(e) = app.run("develop.negative", p) {
        app.toast(ui.ctx(), e);
    }
}

/// A labelled dropdown of `options` (value, label) plus "From Preset" (the empty value) when
/// `from_preset` names what the preset uses; picking one sets `key`. The row wraps, like Zap!'s, so a
/// long "From Preset (…)" never widens the panel; one too long for a row of its own is cut short.
fn choice(app: &mut LightcraftApp, ui: &mut egui::Ui, key: &str, label: &str, current: &str, options: &[(&str, &str)], from_preset: Option<&str>) {
    let t = Tokens::get(ui.ctx());
    let shown = match (current, from_preset) {
        ("", Some(p)) => format!("{} ({})", tr("From Preset"), tr(p)),
        (v, _) => tr(options.iter().find(|(k, _)| *k == v).map_or("From Preset", |(_, l)| *l)).to_string(),
    };
    padded(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(tr(label)).font(t.font(13.0)).color(t.text_dim));
            let r = crate::widgets::dropdown_within(ui, &format!("negative-{key}"), &shown, t.font(14.0), t.text_label, ui.max_rect().width());
            egui::Popup::menu(&r).show(|ui| {
                if from_preset.is_some() && ui.selectable_label(current.is_empty(), tr("From Preset")).clicked() {
                    set(app, ui, json!({ key: "" }));
                }
                for (value, name) in options {
                    if ui.selectable_label(current == *value, tr(name)).clicked() {
                        set(app, ui, json!({ key: value }));
                    }
                }
            });
        });
    });
}

/// The film base / gray point row: a swatch of the picked colour (none: what is used instead),
/// the selector and a clear button.
fn picker_row(app: &mut LightcraftApp, ui: &mut egui::Ui, tool: &str, label: &str, picked: Option<[f64; 3]>, fallback: &str) {
    let t = Tokens::get(ui.ctx());
    padded(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(label)).font(t.font(13.0)).color(t.text_dim));
            let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            match picked {
                Some(c) => {
                    let enc = |v: f64| (lightcraft_color::transfer::linear_to_srgb(v.clamp(0.0, 1.0) as f32) * 255.0).round() as u8;
                    let colour = Color32::from_rgb(enc(c[0]), enc(c[1]), enc(c[2]));
                    ui.painter().rect_filled(r, 4.0, colour);
                    ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(1.0, t.text_dim), egui::StrokeKind::Inside);
                    // (the numbers of the colour shown, 0–255 sRGB, as a colour picker reports them)
                    resp.on_hover_text(format!("RGB {} {} {}", enc(c[0]), enc(c[1]), enc(c[2])));
                }
                None => {
                    ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(1.0, t.text_dim), egui::StrokeKind::Inside);
                    ui.label(egui::RichText::new(tr(fallback)).font(t.font(12.0)).color(t.text_dim));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = app.ui.tool == tool;
                let tip = if tool == "negBase" { "Pick the film base from the unexposed border" } else { "Pick something that should be gray" };
                if crate::widgets::icon_button(ui, tool, Icon::Picker, vec2(28.0, 28.0), active, true, tip).clicked() {
                    if active {
                        app.ui.tool.clear();
                    } else if let Err(e) = app.run(&format!("tool.{tool}"), json!({})) {
                        app.toast(ui.ctx(), e);
                    }
                }
                let clear = if tool == "negBase" { "clearBase" } else { "clearGray" };
                if picked.is_some() && text_button(ui, &format!("negative-{clear}"), "Clear", false).clicked() {
                    set(app, ui, json!({ clear: true }));
                }
            });
        });
    });
}

/// A small dropdown of `options` (value, label) for a Zap! choice kept in the UI state.
pub(crate) fn zap_choice(ui: &mut egui::Ui, key: &str, tip: &str, current: &mut String, options: &[(&str, &str)]) {
    let t = Tokens::get(ui.ctx());
    let shown = options.iter().find(|(v, _)| *v == current.as_str()).or(options.first()).map_or("", |(_, l)| *l);
    let max = ui.max_rect().width();
    // as tall as a dialog row when measured too: the framework sizes a dialog in a measuring pass, where the row
    // would otherwise be only as tall as the dropdown and the footer would cover the last row
    ui.set_min_height(24.0);
    let r = crate::widgets::dropdown_within(ui, key, tr(shown), t.font(13.0), t.text_label, max).on_hover_text(tr(tip));
    egui::Popup::menu(&r).show(|ui| {
        for (value, name) in options {
            if ui.selectable_label(current == value, tr(name)).clicked() {
                *current = (*value).to_string();
            }
        }
    });
}

/// Zap!: find the picture, straighten and crop to it and take the film base from the rebate (one
/// undo step), with where the crop sits and the film format beside it. The rows wrap: a row wider
/// than the panel would widen its contents and push the sliders' values out of sight.
fn zap_row(app: &mut LightcraftApp, ui: &mut egui::Ui) {
    padded(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let tip = "Find the frame on the scan, straighten and crop to it and pick the film base. A crop of your own stays";
            if text_button(ui, "negative-zap", "Zap!", false).on_hover_text(tr(tip)).clicked() {
                let u = &app.ui;
                let p = json!({"margin": u.negative_zap_margin, "format": u.negative_zap_format, "sprockets": u.negative_zap_sprockets, "film": u.negative_zap_film, "straighten": u.negative_zap_straighten});
                if let Err(e) = app.run("develop.negativeZap", p) {
                    app.toast(ui.ctx(), e);
                }
            }
            let tip = "Take back what Zap! did: the conversion is switched off and Zap!'s crop goes back to the full frame. Your other edits stay";
            if text_button(ui, "negative-unzap", "UnZap!", false).on_hover_text(tr(tip)).clicked()
                && let Err(e) = app.run("develop.negativeUnzap", json!({}))
            {
                app.toast(ui.ctx(), e);
            }
            let formats: Vec<(&str, &str)> = FORMATS.iter().map(|f| (f.0, f.1)).collect();
            zap_choice(ui, "negative-zapMargin", "Where the crop sits on the frame's edge", &mut app.ui.negative_zap_margin, &MARGINS);
            zap_choice(ui, "negative-zapFormat", "The film format, for an edge the scan doesn't show", &mut app.ui.negative_zap_format, &formats);
        });
        ui.horizontal_wrapped(|ui| {
            let tip = "Whether the crop keeps 35 mm film's sprocket holes";
            zap_choice(ui, "negative-zapSprockets", tip, &mut app.ui.negative_zap_sprockets, &SPROCKETS);
            zap_choice(ui, "negative-zapStraighten", STRAIGHTEN_TIP, &mut app.ui.negative_zap_straighten, &STRAIGHTENS);
            zap_choice(ui, "negative-zapFilm", "A black-and-white negative converts in grey, its film base taken from the rebate (a coloured one too, as on XP2); a slide is only cropped, never converted", &mut app.ui.negative_zap_film, &FILMS);
        });
    });
}

/// A frame Zap! measured with its roll: the roll's size, and Release to measure the photo on its
/// own again (Zap! on it alone, with the panel's choices).
fn roll_row(app: &mut LightcraftApp, ui: &mut egui::Ui, id: PhotoId, frames: u32) {
    let t = Tokens::get(ui.ctx());
    padded(ui, |ui| {
        ui.horizontal(|ui| {
            let text = crate::i18n::tr_format!("Roll · {frames} photos", frames = frames);
            ui.label(egui::RichText::new(text).font(t.font(13.0)).color(t.text_dim))
                .on_hover_text(tr("The film base and levels are the roll's, measured on all its photos together; the sliders are this photo's own"));
            let tip = "Measure this photo on its own again";
            if text_button(ui, "negative-rollRelease", tr("Release"), false).on_hover_text(tr(tip)).clicked() {
                let u = &app.ui;
                let p = json!({"ids": [id.0], "margin": u.negative_zap_margin, "format": u.negative_zap_format, "sprockets": u.negative_zap_sprockets, "film": "negative", "straighten": u.negative_zap_straighten});
                if let Err(e) = app.run("develop.negativeZap", p) {
                    app.toast(ui.ctx(), e);
                }
            }
        });
    });
}

/// Puts away an armed Film Base or Gray Point selector (its row is gone, or the conversion is off).
fn put_selector_away(app: &mut LightcraftApp) {
    if matches!(app.ui.tool.as_str(), "negBase" | "negGray") {
        app.ui.tool.clear();
    }
}

/// The Done button: as Return (`tool.done`), back to the Edit panel.
fn done_button(app: &mut LightcraftApp, ui: &mut egui::Ui) {
    if text_button(ui, "negative-done", "Done", false).clicked() {
        let _ = app.run("tool.done", json!({}));
    }
}

pub fn show(app: &mut LightcraftApp, ui: &mut egui::Ui, id: PhotoId) {
    let d = app.session.develop_of(id).unwrap_or_default();
    let n = d.negative.clone();
    let t = Tokens::get(ui.ctx());
    header(ui, "Film Scan");
    padded(ui, |ui| {
        let mut on = n.enabled;
        let r = ui.checkbox(&mut on, tr("Film negative"));
        register(ui, "check:negativeOn", r.rect);
        if r.changed() {
            if !on {
                put_selector_away(app);
            }
            set(app, ui, json!({"on": on}));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (label, advanced) in [("Simple", false), ("Advanced", true)] {
                let key = if advanced { "negativeMode-advanced" } else { "negativeMode-simple" };
                if text_button(ui, key, label, n.advanced == advanced).clicked() && n.advanced != advanced {
                    if !advanced {
                        put_selector_away(app);
                    }
                    // (the mode alone: a conversion that is off stays off)
                    set(app, ui, json!({"advanced": advanced, "on": n.enabled}));
                }
            }
        });
    });
    zap_row(app, ui);
    if !n.enabled {
        padded(ui, |ui| {
            ui.label(egui::RichText::new(tr("Switch on to render this scan of a film negative as a positive.")).color(t.text_dim));
            ui.add_space(6.0);
            done_button(app, ui);
        });
        return;
    }
    if let Some(frames) = n.roll {
        roll_row(app, ui, id, frames);
    }
    let preset = lightcraft_pipeline::negative::preset_of(&n);
    padded(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr("Film")).font(t.font(13.0)).color(t.text_dim));
            let r = crate::widgets::dropdown(ui, "negative-preset", preset.name, t.font(14.0), t.text_label);
            egui::Popup::menu(&r).show(|ui| {
                for p in &PRESETS {
                    if ui.selectable_label(p.name == preset.name, p.name).clicked() {
                        set(app, ui, json!({"preset": p.name}));
                    }
                }
            });
        });
    });
    if n.advanced {
        picker_row(app, ui, "negBase", "Film Base", n.base, if n.measured.is_some() { "Measured" } else { "From Preset" });
        picker_row(app, ui, "negGray", "Gray Point", n.gray, "None");
    }
    for c in SIMPLE {
        control(app, ui, &d, c, true);
    }
    if n.advanced {
        divider(ui);
        choice(app, ui, "tone", "Tone", &n.tone, &TONES, Some(label_of(&TONES, preset.tone.name())));
        choice(app, ui, "look", "Color", &n.look, &LOOKS, Some(label_of(&LOOKS, preset.look.name())));
        let wb = if n.wb.is_empty() { "as_is" } else { n.wb.as_str() };
        choice(app, ui, "wb", "White Balance", wb, &WBS, None);
        for c in ADVANCED {
            control(app, ui, &d, c, true);
        }
    }
    divider(ui);
    padded(ui, |ui| {
        ui.horizontal(|ui| {
            if text_button(ui, "negative-measure", "Measure Again", false).clicked() {
                set(app, ui, json!({"measure": true}));
            }
            done_button(app, ui);
        });
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(tr(
                "Zap! finds the frame, straightens and crops to it and picks the film base. Otherwise the film base and levels are measured inside the crop, 8 % in from each edge: crop to the frame and measure again if the holder or the border shows.",
            ))
            .font(t.font(12.0))
            .color(t.text_dim),
        );
    });
}

fn label_of(options: &[(&'static str, &'static str)], name: &str) -> &'static str {
    options.iter().find(|(k, _)| *k == name).map_or("", |(_, l)| *l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lightcraft_pipeline::negative::film::{Look, Tone, WbPreset};

    use std::collections::BTreeSet;

    /// The film model's names are what `develop.negative` takes: each menu lists every one of them,
    /// once.
    #[test]
    fn menus_name_every_choice_of_the_film_model() {
        let keys = |m: &[(&'static str, &'static str)]| m.iter().map(|(k, _)| *k).collect::<Vec<_>>();
        let set = |v: Vec<&'static str>| v.into_iter().collect::<BTreeSet<_>>();
        for (menu, model) in [
            (keys(&TONES), Tone::ALL.iter().map(|(_, n)| *n).collect::<Vec<_>>()),
            (keys(&LOOKS), Look::ALL.iter().map(|(_, n)| *n).collect()),
            (keys(&WBS), WbPreset::ALL.iter().map(|(_, n)| *n).collect()),
        ] {
            assert_eq!(set(menu.clone()).len(), menu.len(), "no entry twice: {menu:?}");
            assert_eq!(set(menu), set(model));
        }
    }
}
