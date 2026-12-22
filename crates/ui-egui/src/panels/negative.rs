//! The Film Scan panel (Photo ▸ Film Scan): a scanned film negative as a positive.
//!
//! Simple shows the film preset and six sliders. Advanced adds the film base and a gray point
//! picked from the scan with the selector (the `negBase` / `negGray` canvas tools, which run
//! `develop.negativePick`), how the measurement balances colour, the tone profile, white balance,
//! colour look, the tone sliders and the toning controls (colour separation, highlight, shadow and
//! mid-tone tints, roll-offs). The sliders are develop controls (`negative.*`); everything else,
//! the measurement border included, goes through `develop.negative`.

use craft::theme::TypeRole;
use egui::{Color32, Sense, vec2};
use lightcraft_catalog::PhotoId;
use lightcraft_pipeline::negative::film::PRESETS;
use serde_json::{Value, json};

use super::edit::control;
use super::right::header;
use crate::LightcraftApp;
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{divider, flyout_row, text_button, text_button_quiet};

/// The Simple panel's sliders.
const SIMPLE: [&str; 6] = ["negative.exposure", "negative.brightness", "negative.contrast", "negative.temp", "negative.tint", "negative.saturation"];

/// The tone sliders Advanced adds.
const ADVANCED: [&str; 7] =
    ["negative.highlights", "negative.shadows", "negative.whites", "negative.blacks", "negative.fade", "negative.glow", "negative.range"];

/// The toning controls under the tone sliders: colour separation, then each tint under its small
/// heading, then the roll-offs.
const TONING: [(Option<&str>, &[&str]); 5] = [
    (None, &["negative.separation"]),
    (Some("Highlight Tint"), &["negative.highlightHue", "negative.highlightAmount", "negative.highlightReach"]),
    (Some("Shadow Tint"), &["negative.shadowHue", "negative.shadowAmount", "negative.shadowReach"]),
    (Some("Mid-tone Tint"), &["negative.midHue", "negative.midAmount"]),
    (None, &["negative.highlightRolloff", "negative.shadowRolloff"]),
];

/// The Border slider: the share of each edge the measurement leaves out, in percent. It is not a
/// develop control (it belongs to the measurement, which `develop.negative` makes), so it has its
/// own spec.
const BORDER: lightcraft_develop::ControlSpec = lightcraft_develop::ControlSpec {
    id: "negative.border",
    label: "Border",
    section: lightcraft_develop::Section::Negative,
    min: 0.0,
    max: 45.0,
    default: lightcraft_develop::DEFAULT_MEASURE_BORDER * 100.0,
    step: 0.5,
    decimals: 1,
    track: lightcraft_develop::Track::Plain,
};

/// The Border slider. A drag or a typed value is shown as it moves, and the scan is measured again
/// once, when it ends: one undo step, with the border the photo keeps for later measurements.
fn border_slider(app: &mut LightcraftApp, ui: &mut egui::Ui, id: PhotoId, stored: f64) {
    let draft_key = egui::Id::unique(("negative-border-draft", id.0));
    let stored = (stored * 1e8).round() / 1e6;
    // A draft belongs to a drag that goes on from frame to frame. When the row was not drawn in the
    // frame before (Simple, another photo, the panel closed), that drag is over and its gesture end
    // never reaches this row: the stored border shows.
    let seen_key = egui::Id::unique(("negative-border-seen", id.0));
    let frame = ui.ctx().cumulative_frame_nr();
    if ui.data(|d| d.get_temp::<u64>(seen_key)).is_none_or(|seen| frame > seen.saturating_add(1)) {
        ui.data_mut(|d| d.remove_temp::<f64>(draft_key));
    }
    ui.data_mut(|d| d.insert_temp(seen_key, frame));
    let draft = ui.data(|d| d.get_temp::<f64>(draft_key));
    let out = crate::widgets::slider_salted(ui, &BORDER, draft.unwrap_or(stored), true, None, egui::Id::unique(id.0));
    if out.cancelled {
        ui.data_mut(|d| d.remove_temp::<f64>(draft_key));
        return;
    }
    let value = out.value.or(draft);
    if out.drag_stopped {
        ui.data_mut(|d| d.remove_temp::<f64>(draft_key));
        if let Some(v) = value.filter(|v| (v - stored).abs() > 1e-9) {
            set(app, ui, json!({"border": v}));
        }
    } else if let Some(v) = out.value {
        ui.data_mut(|d| d.insert_temp(draft_key, v));
    }
}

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

/// How the measurement balances colour: the channel medians brought together (a grey scene
/// average), or the scene's own colour kept.
const BALANCES: [(&str, &str); 2] = [("neutral", "Neutral"), ("scene", "Scene Color")];

/// A label of this panel, in its context ([`crate::i18n::NEGATIVE_CONTEXT`]).
fn tr(source: &str) -> &str {
    crate::i18n::tr_ctx(crate::i18n::NEGATIVE_CONTEXT, source)
}

fn padded(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let gap = craft::ui::runtime::env::Env::of(ui).tokens.space.gap;
    egui::Frame::NONE.inner_margin(crate::widgets::panel_margin(gap.stack, gap.stack)).show(ui, add);
}

/// Runs `develop.negative` with `p`, telling the user when it fails.
fn set(app: &mut LightcraftApp, ui: &egui::Ui, p: Value) {
    if let Err(e) = app.run("develop.negative", p) {
        app.toast(ui.ctx(), e);
    }
}

/// The width of a row's label in the panel; its dropdown takes the rest.
const LABEL_W: f32 = 104.0;

/// A framework dropdown (`Select`) named `label` over `entries` (value, shown text), `width` wide
/// and registered as `combo:{key}`. As [`crate::widgets::select`], with a tooltip. Returns the value
/// picked in this pass when it differs from `current`.
fn pick(ui: &mut egui::Ui, key: &str, label: &str, tip: Option<&str>, current: &str, entries: &[(&str, String)], width: f32) -> Option<String> {
    use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
    use craft::ui::pickers::Select;
    let name = format!("combo:{key}");
    let entries: Vec<Entry<String>> = entries.iter().map(|(value, text)| Entry::new((*value).to_string(), text.clone())).collect();
    let mut select = Select::new(label.to_owned(), Bind::given(current.to_string()), entries.as_slice()).id_salt(("lc-select", &name));
    if let Some(tip) = tip {
        select = select.tooltip(tip.to_owned());
    }
    let (_, rect) = ui.allocate_space(vec2(width.min(ui.available_width()).max(1.0), 24.0));
    let shown = select.show_at(ui, rect);
    // a sizing or measuring run registers no name and takes no pick
    if ui.is_sizing_pass() || craft::ui::runtime::measure::active(ui.ctx()) {
        return None;
    }
    crate::widgets::register_response(name, shown.response.rect, &shown.response);
    shown.events.committed().cloned().filter(|next| ui.is_enabled() && next != current)
}

/// A panel row: `label`, then the dropdown of `entries`. Beside the label when its longest entry
/// fits there, else below it over the whole width, so no entry is ever cut short.
fn row<R>(ui: &mut egui::Ui, label: &str, entries: &[(&str, String)], add: impl FnOnce(&mut egui::Ui, f32) -> R) -> R {
    let t = Tokens::get(ui.ctx());
    let font = Tokens::role(ui, TypeRole::Body);
    let text = |s: &str| egui::RichText::new(s).font(font.clone()).color(t.text_dim);
    let longest = entries.iter().map(|(_, e)| ui.painter().layout_no_wrap(e.clone(), font.clone(), t.text_label).size().x).fold(0.0_f32, f32::max);
    // the room the dropdown's padding and chevron take beside its text
    if ui.available_width() - LABEL_W - ui.spacing().item_spacing.x < longest + 36.0 {
        ui.label(text(label));
        let width = ui.available_width();
        return add(ui, width);
    }
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(LABEL_W, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(LABEL_W);
            ui.label(text(label));
        });
        let width = ui.available_width();
        add(ui, width)
    })
    .inner
}

/// A dropdown of `options` (value, label) setting `key` of the conversion, plus "From Preset" (the
/// empty value) when `from_preset` names what the preset uses.
fn choice(app: &mut LightcraftApp, ui: &mut egui::Ui, key: &str, label: &str, current: &str, options: &[(&str, &str)], from_preset: Option<&str>) {
    let mut entries: Vec<(&str, String)> = Vec::new();
    if let Some(p) = from_preset {
        entries.push(("", format!("{} ({})", tr("From Preset"), tr(p))));
    }
    entries.extend(options.iter().map(|(value, name)| (*value, tr(name).to_string())));
    padded(ui, |ui| {
        let picked = row(ui, tr(label), &entries, |ui, w| pick(ui, &format!("negative-{key}"), tr(label), None, current, &entries, w));
        if let Some(value) = picked {
            set(app, ui, json!({ key: value }));
        }
    });
}

/// A linear channel as 0–255 sRGB, as a colour picker reports it.
fn enc(v: f64) -> u8 {
    (lightcraft_color::transfer::linear_to_srgb(v.clamp(0.0, 1.0) as f32) * 255.0).round() as u8
}

/// The film base / gray point row: a swatch of the picked colour (none: what is used instead),
/// the selector and a clear button.
fn picker_row(app: &mut LightcraftApp, ui: &mut egui::Ui, tool: &str, label: &str, picked: Option<[f64; 3]>, fallback: &str) {
    let t = Tokens::get(ui.ctx());
    padded(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(label)).font(Tokens::role(ui, TypeRole::Body)).color(t.text_dim));
            let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            // (the swatch is painted: its node carries the name and the colour's numbers)
            let name = tr(if tool == "negBase" { "Film Base color" } else { "Gray Point color" });
            let value = match picked {
                Some(c) => format!("RGB {} {} {}", enc(c[0]), enc(c[1]), enc(c[2])),
                None => tr(fallback).to_string(),
            };
            ui.ctx().accesskit_node_builder(resp.id, |node| {
                node.set_role(egui::accesskit::Role::Image);
                node.set_label(name);
                node.set_value(value.clone());
            });
            match picked {
                Some(c) => {
                    let colour = Color32::from_rgb(enc(c[0]), enc(c[1]), enc(c[2]));
                    ui.painter().rect_filled(r, 4.0, colour);
                    ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(1.0, t.text_dim), egui::StrokeKind::Inside);
                    // (the numbers of the colour shown, 0–255 sRGB, as a colour picker reports them)
                    resp.on_hover_text(value);
                }
                None => {
                    ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(1.0, t.text_dim), egui::StrokeKind::Inside);
                    ui.label(egui::RichText::new(tr(fallback)).font(Tokens::role(ui, TypeRole::Label)).color(t.text_dim));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = app.ui.tool == tool;
                // (named by the row's label, the instruction as its hint)
                let how = if tool == "negBase" { "Pick the film base from the unexposed border" } else { "Pick something that should be gray" };
                let tip = format!("{} ({})", tr(label), tr(how));
                if crate::widgets::icon_button(ui, tool, Icon::Picker, vec2(28.0, 28.0), active, true, &tip).clicked() {
                    if active {
                        app.ui.tool.clear();
                    } else if let Err(e) = app.run(&format!("tool.{tool}"), json!({})) {
                        app.toast(ui.ctx(), e);
                    }
                }
                let clear = if tool == "negBase" { "clearBase" } else { "clearGray" };
                if picked.is_some() {
                    let b = text_button_quiet(ui, &format!("negative-{clear}"), "Clear", false);
                    // (the visible text stays "Clear"; the name says which row it clears)
                    let name = if tool == "negBase" { "Clear Film Base" } else { "Clear Gray Point" };
                    crate::widgets::screen_reader_name(ui.ctx(), b.response.id, tr(name));
                    if b.clicked() {
                        set(app, ui, json!({ clear: true }));
                    }
                }
            });
        });
    });
}

/// A dropdown of `options` (value, label) for a Zap! choice kept in the UI state.
pub(crate) fn zap_choice(ui: &mut egui::Ui, key: &str, label: &str, tip: &str, current: &mut String, options: &[(&str, &str)], width: f32) {
    let entries: Vec<(&str, String)> = options.iter().map(|(value, name)| (*value, tr(name).to_string())).collect();
    // an unknown value shows as the first, which is what `develop.negativeZap` then does
    let shown = options.iter().find(|(v, _)| *v == current.as_str()).or(options.first()).map_or("", |(v, _)| *v);
    if let Some(value) = pick(ui, key, crate::i18n::tr(label), Some(tr(tip)), shown, &entries, width) {
        *current = value;
    }
}

/// Zap!: find the picture, straighten and crop to it and take the film base from the rebate (one
/// undo step), with its choices folded away below, each over the whole width under its label.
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
        });
    });
    // folded as the Edit panel folds Curve or Color Mixer: Zap! uses the choices either way
    let open = app.ui.flyout_open("zapOptions");
    if flyout_row(ui, "zapOptions", "Zap! Options", Icon::Sliders, open).clicked() {
        app.ui.toggle_flyout("zapOptions");
    }
    if !open {
        return;
    }
    padded(ui, |ui| {
        let formats: Vec<(&str, &str)> = lightcraft_pipeline::negative_frame::FORMATS.iter().map(|f| (f.0, f.1)).collect();
        let u = &mut app.ui;
        for (key, label, tip, current, options) in [
            ("negative-zapMargin", "Edge", "Where the crop sits on the frame's edge", &mut u.negative_zap_margin, &MARGINS[..]),
            ("negative-zapFormat", "Format", "The film format, for an edge the scan doesn't show", &mut u.negative_zap_format, &formats[..]),
            (
                "negative-zapSprockets",
                "Sprocket holes",
                "Whether the crop keeps 35 mm film's sprocket holes",
                &mut u.negative_zap_sprockets,
                &SPROCKETS[..],
            ),
            ("negative-zapStraighten", "Straighten", STRAIGHTEN_TIP, &mut u.negative_zap_straighten, &STRAIGHTENS[..]),
            (
                "negative-zapFilm",
                "Scanned",
                "A black-and-white negative converts in grey, its film base taken from the rebate (a coloured one too, as on XP2); a slide is only cropped, never converted",
                &mut u.negative_zap_film,
                &FILMS[..],
            ),
        ] {
            let t = Tokens::get(ui.ctx());
            ui.label(egui::RichText::new(crate::i18n::tr(label)).font(t.font(13.0)).color(t.text_dim));
            let width = ui.available_width();
            zap_choice(ui, key, label, tip, current, options, width);
        }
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

/// Whether the active photo converts and shows its Film Base and Gray Point rows: the conversion is
/// on in Advanced and its section is shown (the eye is on). The selector tools need all of it, so a
/// click can't switch another photo's conversion on.
pub fn selectors_available(app: &LightcraftApp) -> bool {
    app.session
        .active()
        .and_then(|id| app.session.develop_of(id))
        .is_some_and(|d| d.negative.enabled && d.negative.advanced && d.section_enabled("negative"))
}

/// Puts away an armed Film Base or Gray Point selector (its row is gone, or the conversion is off).
pub fn put_selector_away(app: &mut LightcraftApp) {
    if matches!(app.ui.tool.as_str(), "negBase" | "negGray") {
        app.ui.tool.clear();
    }
}

/// Film formats Crop to Frame can be told (value for `crop.toFilmFrame`'s `format`, label).
pub(crate) const FORMATS: [(&str, &str); 9] = [
    ("auto", "Auto"),
    ("35mm", "35 mm"),
    ("half", "Half frame"),
    ("pano", "Panoramic"),
    ("6x4.5", "6×4.5"),
    ("6x6", "6×6"),
    ("6x7", "6×7"),
    ("6x8", "6×8"),
    ("6x9", "6×9"),
];

/// The detectors Crop to Frame can use (value for `crop.toFilmFrame`'s `method`, label).
pub(crate) const METHODS: [(&str, &str); 3] = [("auto", "Auto"), ("holder", "Film holder"), ("picture", "Picture")];

/// The labels of the two Crop to Frame choices.
pub(crate) const FORMAT_LABEL: &str = "Film format";
pub(crate) const METHOD_LABEL: &str = "Method";

/// The messages after Crop to Frame, by the method that found the frame.
pub(crate) const CROPPED_FROM_HOLDER: &str = "Cropped to the frame found from the film holder";
pub(crate) const CROPPED_FROM_PICTURE: &str = "Cropped to the frame found from the picture";

/// The saved choice `value` when `options` has it, else the first (Auto): a settings file from
/// another version may hold a name this one does not know.
fn known<'a>(value: &'a str, options: &[(&'a str, &str)]) -> &'a str {
    options.iter().map(|(v, _)| *v).find(|v| *v == value).unwrap_or("auto")
}

/// The Film format and Method choices for Crop to Frame, remembered in the settings.
fn frame_options(app: &mut LightcraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    for (key, label, options) in [("negative-frameFormat", FORMAT_LABEL, &FORMATS[..]), ("negative-frameMethod", METHOD_LABEL, &METHODS[..])] {
        let current =
            known(if key == "negative-frameFormat" { &app.ui.settings.film_format } else { &app.ui.settings.frame_method }, options).to_string();
        let items: Vec<(&str, &str, &str)> = options.iter().map(|(v, name)| (*v, *name, *v)).collect();
        padded(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr(label)).font(Tokens::role(ui, TypeRole::Body)).color(t.text_dim));
                if let Some(value) = crate::widgets::menu_dropdown(ui, key, label, "", &items, &current) {
                    let slot = if key == "negative-frameFormat" { &mut app.ui.settings.film_format } else { &mut app.ui.settings.frame_method };
                    *slot = value.to_string();
                }
            });
        });
    }
}

/// The Crop to Frame button: `crop.toFilmFrame` with the saved Film format and Method, saying which
/// method found the frame, or why none did and which method was tried.
fn crop_to_frame_button(app: &mut LightcraftApp, ui: &mut egui::Ui) {
    if text_button(ui, "negative-crop-frame", "Crop to Frame", false).clicked() {
        let format = known(&app.ui.settings.film_format, &FORMATS).to_string();
        let method = known(&app.ui.settings.frame_method, &METHODS).to_string();
        // the command refuses to run over a slider drag, so the click ends it first
        app.end_drag();
        match app.run("crop.toFilmFrame", json!({"format": format, "method": method})) {
            Ok(r) => {
                let text = match r.get("method").and_then(Value::as_str) {
                    Some("holder") => CROPPED_FROM_HOLDER,
                    _ => CROPPED_FROM_PICTURE,
                };
                let mut message = crate::i18n::tr(text).to_string();
                // what the command did besides cropping: said, not shown as a plain success
                let fell_back = r.get("note").is_some();
                if fell_back {
                    message = crate::i18n::tr_format!(
                        "{cropped}. The picked film base found no frame, so the base estimated from the scan was used",
                        cropped = message
                    );
                }
                let not_measured = r.get("notMeasured").and_then(Value::as_str);
                if let Some(why) = not_measured {
                    message = crate::i18n::tr_format!(
                        "{cropped}. The crop could not be measured, so the film preset's levels are used: {why}",
                        cropped = message,
                        why = why
                    );
                }
                if fell_back || not_measured.is_some() {
                    app.toast_for(ui.ctx(), message, 6.0);
                } else {
                    app.toast(ui.ctx(), message);
                }
            }
            Err(e) => app.toast_error(ui.ctx(), e),
        }
    }
}

/// The Done button: as Return (`tool.done`), back to the Edit panel.
fn done_button(app: &mut LightcraftApp, ui: &mut egui::Ui) {
    if text_button(ui, "negative-done", "Done", false).clicked()
        && let Err(error) = app.run("tool.done", json!({}))
    {
        app.toast_error(ui.ctx(), error);
    }
}

pub fn show(app: &mut LightcraftApp, ui: &mut egui::Ui, id: PhotoId) {
    let gap = craft::ui::runtime::env::Env::of(ui).tokens.space.gap;
    let d = app.session.develop_of(id).unwrap_or_default();
    let n = d.negative.clone();
    let t = Tokens::get(ui.ctx());
    // an armed selector belongs to the photo it was armed on: another photo's panel may have no row for it
    // (the renderer converts only while the section's eye is on too, so the panel shows that as on)
    let hidden = n.enabled && !d.section_enabled("negative");
    let shown = n.enabled && !hidden;
    if !shown || !n.advanced {
        put_selector_away(app);
    }
    header(ui, "Film Scan");
    padded(ui, |ui| {
        let mut on = shown;
        use craft::ui::choice::Checkbox;
        use craft::ui::contract::{Bind, Props as _, Show as _};
        let check = Checkbox::new(Bind::bound(&mut on)).id_salt("negativeOn").label(tr("Film negative").to_owned()).show(ui);
        let real = !ui.is_sizing_pass() && !craft::ui::runtime::measure::active(ui.ctx());
        if real {
            crate::widgets::register_response("check:negativeOn", check.response.rect, &check.response);
        }
        if real && ui.is_enabled() && on != shown {
            if !on {
                put_selector_away(app);
            }
            set(app, ui, json!({"on": on}));
        }
        ui.add_space(gap.stack);
        // (a conversion whose section is hidden keeps its mode until it is shown: a mode change sends
        // `on`, and either value would change more than the mode)
        ui.add_enabled_ui(!hidden, |ui| {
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
    });
    zap_row(app, ui);
    if !shown {
        padded(ui, |ui| {
            ui.label(egui::RichText::new(tr("Switch on to render this scan of a film negative as a positive.")).color(t.text_dim));
            ui.add_space(gap.stack);
            ui.horizontal_wrapped(|ui| {
                crop_to_frame_button(app, ui);
                done_button(app, ui);
            });
        });
        frame_options(app, ui);
        return;
    }
    if let Some(frames) = n.roll {
        roll_row(app, ui, id, frames);
    }
    let preset = lightcraft_pipeline::negative::preset_of(&n);
    let presets: Vec<(&str, String)> = PRESETS.iter().map(|p| (p.name, p.name.to_string())).collect();
    padded(ui, |ui| {
        if let Some(name) = row(ui, tr("Film"), &presets, |ui, w| pick(ui, "negative-preset", tr("Film"), None, preset.name, &presets, w)) {
            set(app, ui, json!({"preset": name}));
        }
    });
    if n.advanced {
        picker_row(app, ui, "negBase", "Film Base", n.base, if n.measured.is_some() { "Measured" } else { "From Preset" });
        picker_row(app, ui, "negGray", "Gray Point", n.gray, "None");
        choice(app, ui, "balance", "Measure", if n.measure_neutral { "neutral" } else { "scene" }, &BALANCES, None);
        border_slider(app, ui, id, n.measure_border);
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
        for (title, ids) in TONING {
            if let Some(title) = title {
                crate::panels::edit::sub_title(ui, title);
            }
            for c in ids {
                control(app, ui, &d, c, true);
            }
        }
    }
    divider(ui);
    frame_options(app, ui);
    padded(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            crop_to_frame_button(app, ui);
            if text_button(ui, "negative-measure", "Measure Again", false).clicked() {
                set(app, ui, json!({"measure": true}));
            }
            done_button(app, ui);
        });
        // (several frames selected: the roll's frames measured together, one measurement for all of them)
        if app.session.selected().len() > 1 && text_button(ui, "negative-roll", "Measure Selection as a Roll", false).clicked() {
            // (a slider drag still open on one of the frames would make the command refuse)
            app.end_drag();
            if let Err(e) = app.run("develop.negativeRoll", json!({})) {
                app.toast_error(ui.ctx(), e);
            }
        }
        ui.add_space(gap.stack);
        ui.label(
            egui::RichText::new(crate::i18n::tr_format!(
                "Zap! finds the frame, straightens and crops to it and picks the film base. Otherwise the film base and levels are measured inside the crop, {} % in from each edge: crop to the frame and measure again if the holder or the border shows.",
               format!("{}", (n.measure_border * 1e8).round() / 1e6)
            ))
            .font(Tokens::role(ui, TypeRole::Label))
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
