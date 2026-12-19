//! Where LightCraft Film Scan (this fork) looks for updates: its own releases, not the official
//! ones, which would replace this build and have no Convert Negative.
//!
//! craft-update's own check can't read them. The fork tags `v<upstream>-filmscan[.N]`, a
//! pre-release to semver, which that check never offers; the app calls itself
//! `<upstream>+filmscan[.N]`, whose build metadata semver ignores, so a rebuild on the same
//! upstream version would not count as newer. Both are compared here in the tag's spelling.
//!
//! The release found is not handed to craft-update either: its prompt offers to install on any
//! copy outside the package managers' folders, which the fork's releases have no files for. The
//! prompt is opened here and only offers the download page.

use std::sync::{Arc, Mutex, PoisonError};

use craft::ui::dialog::{DialogHost, DialogResult};
use craft_update::http::Fetched;
use craft_update::self_update::current_version;
use craft_update::stack_dialogs::{UpdateChoice, UpdatePromptDialog};
use craft_update::updater::CheckSource;
use craft_update::{Http, Release, Version, is_newer, parse_github_release_list, parse_version};
use serde_json::Value;

use crate::UPDATE_APP;

/// The newer release the check found, and the prompt that offers it.
#[derive(Default)]
pub(crate) struct Offer {
    /// Filled on the check's thread, taken by the next frame.
    found: Arc<Mutex<Option<Release>>>,
    /// Holds only the prompt of this offer: the updater's own host takes every prompt it finds.
    host: DialogHost,
    /// The release page of the release on offer, while its prompt is open.
    page: Option<String>,
}

impl Offer {
    /// The check the updater runs, on its own thread. It keeps a newer release for [`Self::show`]
    /// and tells the updater of none, so the updater never installs anything.
    pub(crate) fn source(&self) -> CheckSource {
        let found = Arc::clone(&self.found);
        Arc::new(move || {
            if let Some(release) = newest()? {
                *found.lock().unwrap_or_else(PoisonError::into_inner) = Some(release);
            }
            Ok(None)
        })
    }

    pub(crate) fn is_open(&self) -> bool {
        self.page.is_some()
    }

    /// Draws the prompt while a release is on offer. Returns the page to open once the user
    /// chose Download.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> Option<String> {
        if let Some(release) = self.found.lock().unwrap_or_else(PoisonError::into_inner).take() {
            self.page = Some(release.html_url.clone());
            let mut prompt = UpdatePromptDialog::new(release, running_version(), false);
            prompt.set_app(&UPDATE_APP);
            self.host.open(prompt);
        }
        self.page.as_ref()?;
        crate::dialogs::host_ui(ctx, egui::Id::unique("lightcraft.updates.offer"), |ui| self.host.run(ui));
        let result = self.host.take::<UpdatePromptDialog>()?;
        let page = self.page.take()?;
        matches!(result, DialogResult::Ok(UpdateChoice::Download)).then(|| {
            // Only ever a page of this fork, whatever the answer from GitHub named.
            if page.starts_with(&format!("https://github.com/{}/", UPDATE_APP.repo)) { page } else { UPDATE_APP.releases_url() }
        })
    }
}

/// `LIGHTCRAFT_FILMSCAN_PRETEND_VERSION` stands in for the version, to try the offer.
fn running_version() -> String {
    current_version(&UPDATE_APP, env!("CARGO_PKG_VERSION")).map_or_else(|| env!("CARGO_PKG_VERSION").to_string(), |v| v.to_string())
}

/// Asks GitHub for a Film Scan release newer than the running one.
fn newest() -> Result<Option<Release>, String> {
    let http = Http::new(&format!("{}/Update", UPDATE_APP.id))?;
    let url = format!("https://api.github.com/repos/{}/releases?per_page=30", UPDATE_APP.repo);
    match http.get_api(&url, None)? {
        Fetched::Body { text, .. } => offered(&text, &running_version()),
        Fetched::RateLimited { .. } => Err("GitHub's request limit was reached".into()),
        Fetched::NotModified | Fetched::NotFound => Ok(None),
    }
}

/// The newest Film Scan release in GitHub's release list `json`, if it is newer than `running`.
/// Drafts, releases marked as pre-releases and tags of another kind are passed over.
fn offered(json: &str, running: &str) -> Result<Option<Release>, String> {
    let mut list: Value = serde_json::from_str(json).map_err(|e| format!("unreadable answer from GitHub ({e})"))?;
    if let Some(releases) = list.as_array_mut() {
        releases.retain(|r| r["prerelease"].as_bool() != Some(true) && r["tag_name"].as_str().is_some_and(|tag| tag.contains("-filmscan")));
    }
    // "Pre-releases" allowed: to semver every Film Scan tag is one.
    let latest = parse_github_release_list(&list.to_string(), UPDATE_APP.repo, true)?;
    let running = parse_version(running).map(as_tagged);
    Ok(latest.filter(|release| release.version.as_ref().zip(running.as_ref()).is_some_and(|(new, old)| is_newer(new, old))))
}

/// `0.21.1+filmscan.17` as its release tag spells it, `0.21.1-filmscan.17`; any other version as
/// it is.
fn as_tagged(version: Version) -> Version {
    if !version.build.as_str().starts_with("filmscan") {
        return version;
    }
    parse_version(&format!("{}.{}.{}-{}", version.major, version.minor, version.patch, version.build.as_str())).unwrap_or(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered_tag(tags: &[&str], running: &str) -> Option<String> {
        let list: Vec<Value> = tags.iter().map(|tag| serde_json::json!({ "tag_name": tag, "assets": [] })).collect();
        offered(&Value::from(list).to_string(), running).unwrap().map(|release| release.tag)
    }

    #[test]
    fn a_later_film_scan_release_is_offered() {
        let tags = ["v0.21.1-filmscan.9", "v0.21.1-filmscan.17", "v0.21.1-filmscan"];
        for older in ["0.21.1+filmscan", "0.21.1+filmscan.10"] {
            assert_eq!(offered_tag(&tags, older).as_deref(), Some("v0.21.1-filmscan.17"), "{older}");
        }
        // on a newer upstream version the count starts over
        assert_eq!(offered_tag(&["v0.22.0-filmscan"], "0.21.1+filmscan.17").as_deref(), Some("v0.22.0-filmscan"));
    }

    #[test]
    fn the_running_release_older_ones_and_other_tags_are_not_offered() {
        let tags = ["v0.21.1-filmscan.17", "v0.21.1-filmscan.10", "v9.0.0"];
        for running in ["0.21.1+filmscan.17", "0.21.1+filmscan.18", "0.22.0+filmscan"] {
            assert_eq!(offered_tag(&tags, running), None, "{running}");
        }
    }

    #[test]
    fn a_found_release_is_only_offered_for_download() {
        let mut offer = Offer::default();
        *offer.found.lock().unwrap() = Some(Release { tag: "v99.0.0-filmscan".into(), ..Release::default() });
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            assert_eq!(offer.show(ui.ctx()), None);
        });
        output.textures_delta.clear();
        assert!(offer.is_open(), "the found release is on offer");
        assert!(offer.host.get_mut::<UpdatePromptDialog>().is_some(), "in a prompt of its own");
    }
}
