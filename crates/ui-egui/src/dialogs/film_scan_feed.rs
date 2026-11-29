//! Where LightCraft Film Scan (this fork) looks for updates: its own releases, not the official
//! ones, which would replace this build and have no Convert Negative.
//!
//! craft-update's own check can't read them. The fork tags `v<upstream>-filmscan[.N]`, a
//! pre-release to semver, which that check never offers; the app calls itself
//! `<upstream>+filmscan[.N]`, whose build metadata semver ignores, so a rebuild on the same
//! upstream version would not count as newer. Both are compared here in the tag's spelling.

use std::sync::Arc;

use craft_update::http::Fetched;
use craft_update::self_update::current_version;
use craft_update::updater::CheckSource;
use craft_update::{Http, Release, Version, is_newer, parse_github_release_list, parse_version};
use serde_json::Value;

use crate::UPDATE_APP;

/// The check the updater runs, on its own thread.
pub(crate) fn source() -> CheckSource {
    Arc::new(|| {
        let http = Http::new(&format!("{}/Update", UPDATE_APP.id))?;
        let url = format!("https://api.github.com/repos/{}/releases?per_page=30", UPDATE_APP.repo);
        match http.get_api(&url, None)? {
            Fetched::Body { text, .. } => {
                // `LIGHTCRAFT_FILMSCAN_PRETEND_VERSION` stands in for the version, to try the offer.
                let running = current_version(&UPDATE_APP, env!("CARGO_PKG_VERSION")).map(|v| v.to_string());
                offered(&text, running.as_deref().unwrap_or_default())
            }
            Fetched::RateLimited { .. } => Err("GitHub's request limit was reached".into()),
            Fetched::NotModified | Fetched::NotFound => Ok(None),
        }
    })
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
}
