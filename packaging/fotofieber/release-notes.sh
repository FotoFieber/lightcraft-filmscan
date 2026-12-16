#!/usr/bin/env bash
# Write the release notes of LightCraft Film Scan, the FotoFieber build with Convert Negative
# (Markdown, to stdout).
#
#   packaging/fotofieber/release-notes.sh v0.21.1 > dist/fotofieber/notes.md
#
# <upstream-tag> is the storytold/lightcraft release this build is based on. Every commit in
# <upstream-tag>..[ref] (default HEAD) is listed by where it comes from: an open upstream pull request, or this fork.
# Screenshots in dist/fotofieber/screenshots/*.png are embedded from the release's assets.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BASE="${1:?usage: release-notes.sh <upstream-tag> [ref]}"
# The build's commit: HEAD, or a published tag when rewriting that release's notes.
REF="${2:-HEAD}"
FORK=FotoFieber/lightcraft-filmscan
UPSTREAM=storytold/lightcraft
VERSION="$(git -C "$ROOT" show "$REF:Cargo.toml" | awk '/^\[/ { p = ($0 == "[workspace.package]"); next } p && $1 == "version" { gsub(/[" ]/, "", $3); print $3; exit }')"
# The tag follows the version: 0.21.1+filmscan -> v0.21.1-filmscan, 0.21.1+filmscan.2 -> v0.21.1-filmscan.2.
TAG="$BASE-${VERSION#*+}"
git -C "$ROOT" rev-parse -q --verify "$BASE^{commit}" >/dev/null || { echo "error: no tag $BASE" >&2; exit 1; }

# Upstream commits past the tag, merged in from upstream's main before it was tagged again: the newest commit of
# UPSTREAM_REF (default origin/main; fetch it first) that this build contains. They are upstream's work, so they
# get one line below instead of being listed as ours.
UPSTREAM_REF="${UPSTREAM_REF:-origin/main}"
UP=""
if git -C "$ROOT" rev-parse -q --verify "$UPSTREAM_REF^{commit}" >/dev/null; then
  UP="$(git -C "$ROOT" merge-base "$REF" "$UPSTREAM_REF")"
  # Only when the tag doesn't already contain it: a build on the plain tag has nothing extra from upstream.
  # (Release tags may sit on a release branch beside main, so this can't ask whether the tag precedes it.)
  if git -C "$ROOT" merge-base --is-ancestor "$UP" "$BASE"; then
    UP=""
  fi
fi
not_up=(${UP:+--not "$UP"})

# Commits of the open upstream pull requests, matched by subject: "<subject prefix>|<PR> [<PR> ...]".
PRS=(
  "Convert Negative 2/4:|3985"
  "Convert Negative 3/4:|3986"
  "Convert Negative 4/4:|3987"
  "Convert Negative 2/4–4/4:|3985 3986 3987"
  "LR-IMP: the import review remembers where copies go|4034"
  "keep narrow measured ranges representable|5624"
  "take exact levels for unresolvable ranges|5624"
  "raise the exact path cutoff|5624"
  "share the levelled positive with the neutral pick|5624"
)

commits() { git -C "$ROOT" log --reverse --no-merges --format='%H%x09%ae%x09%s' "$BASE..$REF" ${not_up[@]+"${not_up[@]}"}; }
line() { printf -- '- %s ([`%s`](https://github.com/%s/commit/%s))\n' "$3" "${1:0:8}" "$FORK" "$1"; }
first() { git -C "$ROOT" log --reverse --no-merges --format='%H' --grep="$1" "$BASE..$REF" ${not_up[@]+"${not_up[@]}"} | head -1; }
short() { local h; h="$(first "$1")"; [[ -n "$h" ]] && printf '[`%s`](https://github.com/%s/commit/%s)' "${h:0:8}" "$FORK" "$h"; }

pr_of() {
  local s="$1" e
  for e in "${PRS[@]}"; do
    [[ "$s" == "${e%%|*}"* ]] && { echo "${e##*|}"; return 0; }
  done
  return 1
}

# Video import: the commits of two open upstream pull requests, all by one author, so matched by author, not subject.
VIDEO_AUTHOR="${VIDEO_AUTHOR:-d-rouge}"

# Our commits by kind, from the subject.
kind_of() {
  case "$1" in
    "FotoFieber build:"* | "Release tooling"* | "Local build:"*) echo build ;;
    German:* | *"German labels"*) echo i18n ;;
    *Zap!* | *"Film Scan"* | *roll* | *"tool strip"*) echo zap ;;
    *) echo fix ;;
  esac
}

video_hashes=" $(git -C "$ROOT" log --no-merges --author="$VIDEO_AUTHOR" --format='%H' "$BASE..$REF" ${not_up[@]+"${not_up[@]}"} | tr '\n' ' ')"
from_video="" from_prs="" ours_fix="" ours_zap="" ours_i18n="" ours_build="" n_ours=0
while IFS=$'\t' read -r hash email subject; do
  if [[ "$video_hashes" == *" $hash "* ]]; then
    from_video+="$(line "$hash" "$email" "$subject")"$'\n'
  elif pr="$(pr_of "$subject")"; then
    links=""
    for n in $pr; do links+="${links:+, }[#$n](https://github.com/$UPSTREAM/pull/$n)"; done
    from_prs+="$(line "$hash" "$email" "$subject") — $links"$'\n'
  else
    n_ours=$((n_ours + 1))
    l="$(line "$hash" "$email" "$subject")"$'\n'
    case "$(kind_of "$subject")" in
      fix) ours_fix+="$l" ;;
      zap) ours_zap+="$l" ;;
      i18n) ours_i18n+="$l" ;;
      build) ours_build+="$l" ;;
    esac
  fi
done < <(commits)

# What changed since the previous release of this build (a v*-filmscan* tag before this one).
prev="$(git -C "$ROOT" tag --merged "$REF" --sort=-creatordate --list 'v*-filmscan*' | grep -vx "$TAG" | head -1 || true)"
since=""
if [[ -n "$prev" ]]; then
  while IFS=$'\t' read -r hash email subject; do
    since+="$(line "$hash" "$email" "$subject")"$'\n'
  done < <(git -C "$ROOT" log --reverse --no-merges --format='%H%x09%ae%x09%s' "$prev..$REF" "^$BASE" ${not_up[@]+"${not_up[@]}"})
fi

video_block=""
if [[ -n "$from_video" ]]; then
  video_block="### 2b. Video import, from open upstream pull requests by [@d-rouge](https://github.com/d-rouge)"$'\n\n'"Not yet merged upstream: [#2822](https://github.com/$UPSTREAM/pull/2822) (import and catalog MP4, MOV and M4V clips) and [#4121](https://github.com/$UPSTREAM/pull/4121) (Remove Location Info checks embedded metadata before an Original copy), which it depends on. Adapted by us while merging: the clip metadata reader uses #4121's reworked XMP parser and checks a clip's place properties itself, and the catalog format number is not raised."$'\n\n'"$from_video"$'\n'
fi

# A new upstream release since the previous release of this build gets one line: its commits are not ours.
base_line=""
if [[ -n "$prev" ]] && ! git -C "$ROOT" merge-base --is-ancestor "$BASE" "$prev"; then
  base_line="- Now based on [LightCraft $BASE](https://github.com/$UPSTREAM/releases/tag/$BASE); see its release notes for upstream's changes."$'\n'
fi

# Upstream's commits after the tag that this build contains (see UP above).
up_line="" up_block="" up_intro="" up_also="" based="$BASE"
if [[ -n "$UP" ]]; then
  n_up="$(git -C "$ROOT" rev-list --count --no-merges "$BASE..$UP")"
  up_short="$(git -C "$ROOT" rev-parse --short=8 "$UP")"
  up_link="[\`$up_short\`](https://github.com/$UPSTREAM/commit/$UP)"
  up_compare="[$BASE...$up_short](https://github.com/$UPSTREAM/compare/$BASE...$UP)"
  based="$BASE + main at \`$up_short\`"
  up_intro=", plus upstream's \`main\` up to $up_link ($n_up commits after $BASE, not yet in a LightCraft release)"
  up_also=", plus upstream's \`main\` as described in 1b"
  up_line="- LightCraft's own \`main\` after $BASE, up to $up_link: $n_up commits by the ArtCraft team and the LightCraft contributors, all of them upstream's work ($up_compare)."$'\n'
  up_block="### 1b. Upstream \`main\` after $BASE"$'\n\n'"This build also contains upstream's \`main\` up to $up_link: $n_up commits after $BASE, not yet in a LightCraft release. They are upstream's work, listed in full at $up_compare. The \`.diff\` and the patch series below include them, because they are measured against $BASE."$'\n\n'
fi

since_block=""
if [[ -n "$since$base_line$up_line" ]]; then
  since_block="## What's new since ${prev:-$BASE}"$'\n\n'"$base_line$up_line$since"$'\n'
fi

# macOS and Windows builds, when fetch-builds.sh downloaded them for this version.
other_rows=""
other_install=""
if [[ -f "$ROOT/dist/fotofieber/lightcraft-filmscan-$VERSION-macos-universal.zip" ]]; then
  other_rows+="| [\`lightcraft-filmscan-$VERSION-macos-universal.zip\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-$VERSION-macos-universal.zip) | macOS 11 or newer, Apple silicon and Intel: **LightCraft Film Scan.app** |"$'\n'
  other_rows+="| [\`lightcraft-filmscan-cli-$VERSION-macos-universal.zip\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-cli-$VERSION-macos-universal.zip) | the command-line tool for macOS, \`lightcraft-filmscan-cli\` |"$'\n'
  other_install+="**macOS:** unzip, drag **LightCraft Film Scan** to Applications. Take the ZIP **without** \`cli\` in its name. The \`cli\` ZIP and \"Source code\" only unpack to a folder of files, not an app; renaming that folder to \`.app\` does not help. The app is not signed by Apple, so macOS refuses the first start: open System Settings ▸ Privacy & Security and click **Open Anyway** (or run \`xattr -dr com.apple.quarantine \"/Applications/LightCraft Film Scan.app\"\`). Settings: \`~/Library/Application Support/LightCraft Film Scan\`."$'\n\n'
fi
if [[ -f "$ROOT/dist/fotofieber/lightcraft-filmscan-$VERSION-windows-x64.zip" ]]; then
  other_rows+="| [\`lightcraft-filmscan-$VERSION-windows-x64.zip\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-$VERSION-windows-x64.zip) | Windows 10 and 11 on x64: a folder to unzip anywhere, no installer |"$'\n'
  other_install+="**Windows:** unzip and start \`lightcraft-filmscan.exe\` in the folder **LightCraft Film Scan**. It is not signed, so SmartScreen asks first: **More info ▸ Run anyway**. Settings: \`%APPDATA%\\LightCraft Film Scan\`."$'\n\n'
fi
if [[ -n "$other_install" ]]; then
  # Name only the builds this release has.
  platforms=""
  [[ -f "$ROOT/dist/fotofieber/lightcraft-filmscan-$VERSION-macos-universal.zip" ]] && platforms="macOS"
  [[ -f "$ROOT/dist/fotofieber/lightcraft-filmscan-$VERSION-windows-x64.zip" ]] && platforms+="${platforms:+ and }Windows"
  # What the maintainer tried for this version, one sentence per platform. Empty until someone did; check
  # again before each release.
  tested=" The maintainer tried a locally built Linux version and a locally built Windows version of the same code (Windows 11 in a virtual machine); the macOS and Windows ZIPs attached here were not tried by hand."
  other_install+="> [!WARNING]"$'\n'"> **Use at your own risk.** The $platforms builds come from GitHub Actions (\`.github/workflows/fotofieber-build.yml\`) and are not signed. GitHub checks that the command-line tool starts and renders the demo library.${tested} Keep backups of your photos, and please [report](https://github.com/$FORK/issues) what works and what doesn't."$'\n\n'
fi

shots=""
if compgen -G "$ROOT/dist/fotofieber/screenshots/*.png" >/dev/null; then
  for f in "$ROOT"/dist/fotofieber/screenshots/*.png; do
    name="$(basename "$f")"
    case "$name" in
      1-the-negative-scan.png) caption="A camera scan of a 35 mm colour negative in its holder, as imported" ;;
      2-photo-film-scan-zap.png) caption="Photo ▸ Film Scan ▸ Zap!… on a roll: film, format, sprocket holes, edge, and each photo on its own or as one roll" ;;
      3-zapped-with-the-film-scan-panel.png) caption="After Zap!: the frame found, straightened, cropped and converted, with the Film Scan panel" ;;
      4-the-roll-converted.png) caption="The whole roll, each photo measured on its own" ;;
      5-measured-as-one-roll.png) caption="The same frame measured as one roll: one colour measurement for all six photos" ;;
      *) caption="${name%.png}"; caption="${caption#[0-9]*-}"; caption="${caption//-/ }"; caption="${caption^}" ;;
    esac
    shots+="**${caption}**"$'\n\n'"![${caption}](https://github.com/$FORK/releases/download/$TAG/$name)"$'\n\n'
  done
fi

cat <<EOF
**LightCraft Film Scan** is LightCraft **$based** with **Convert Negative**: film negative scans to positives, Zap! (find the frame,
straighten, crop and measure the film base in one step) and a roll mode. Version \`$VERSION\`.

This is **not an official LightCraft release**. It is based on
[LightCraft $BASE](https://github.com/$UPSTREAM/releases/tag/$BASE) by the ArtCraft team and the LightCraft
contributors (MIT OR Apache-2.0)${up_intro}, plus the changes listed below. Report problems with this build
[here](https://github.com/$FORK/issues), not upstream.

**Why this fork exists:** it is a playground for Linux, Windows and macOS users to explore film development features
(turning negative and slide scans into positives, Zap!, the roll mode) and to give feedback on them, before they may
come to LightCraft itself. What proves useful is meant to go upstream; once LightCraft ships these features, the official
version is the one to use.

${since_block}## Download

This is an unofficial playground build: **use it at your own risk**, without any warranty (see the licences).

| File | For |
|---|---|
| [\`lightcraft-filmscan-$VERSION-linux-x86_64.deb\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-$VERSION-linux-x86_64.deb) | Debian, Ubuntu, Linux Mint, Zorin OS, Pop!_OS, ... on x86_64 with glibc ≥ 2.35 (Ubuntu 22.04 / Debian 12 or newer) |
${other_rows}| [\`SHA256SUMS.txt\`](https://github.com/$FORK/releases/download/$TAG/SHA256SUMS.txt) | checksums of the packages |
| [\`lightcraft-filmscan-$VERSION-vs-$BASE.diff\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-$VERSION-vs-$BASE.diff) | the whole difference to LightCraft $BASE as one unified diff (\`git apply\` on a $BASE checkout) |
| [\`lightcraft-filmscan-patches-$BASE.tar.gz\`](https://github.com/$FORK/releases/download/$TAG/lightcraft-filmscan-patches-$BASE.tar.gz) | the same changes commit by commit, as \`git format-patch\` files |
| Source code (zip / tar.gz) | the full source of this build, tag \`$TAG\` |

Install: \`sudo apt install ./lightcraft-filmscan-$VERSION-linux-x86_64.deb\`. It installs **beside** an official
LightCraft: menu entry **LightCraft Film Scan**, commands \`lightcraft-filmscan\` and \`lightcraft-filmscan-cli\`, its own
settings (\`~/.config/lightcraft-filmscan\`) and its own library (\`~/Pictures/LightCraft Film Scan Library\`), so the
official LightCraft never opens photos with film settings it doesn't know. \`LIGHTCRAFT_CONFIG_DIR\` and
\`LIGHTCRAFT_LIBRARY\` choose other folders.
**Don't open the library of an official LightCraft with this build.** It is a test build: it may upgrade that library, and the official LightCraft doesn't know all of its film settings. Work on a copy if you must, and keep a backup.
Built on Ubuntu 22.04 with Rust and the craft-fonts CJK faces, like the official packages.

**HEIC/HEIF:** every package of this release (Linux, Windows and macOS) is built with support for opening HEIC/HEIF
photos.

${other_install}
${shots:+## Screenshots

$shots}## Where the differences come from

All changes: [$UPSTREAM $BASE...$FORK $TAG](https://github.com/$UPSTREAM/compare/$BASE...FotoFieber:lightcraft-filmscan:$TAG).

### 1. Already in upstream LightCraft

- **Convert Negative 1/4** — \`lightcraft-film\`, the negative conversion maths
  ([#2490](https://github.com/$UPSTREAM/pull/2490), by [@smyrgeorge](https://github.com/smyrgeorge)), ported from
  his [Film Lab](https://github.com/smyrgeorge/film-lab) (MIT).
- **Convert Negative 2/4** — the settings and the pipeline stage
  ([#5617](https://github.com/$UPSTREAM/pull/5617), by [@manueldeprada](https://github.com/manueldeprada) with
  [@smyrgeorge](https://github.com/smyrgeorge)'s commits, replacing [#3985](https://github.com/$UPSTREAM/pull/3985)).

Both are part of $BASE, without commands, a menu or a panel.

Also merged into upstream's \`main\` since 2026-12-14, but not yet in a LightCraft release. This build contains them (as part of 1b):

- **Convert Negative 3/4** — the engine commands
  ([#5661](https://github.com/$UPSTREAM/pull/5661), by [@manueldeprada](https://github.com/manueldeprada), replacing
  [#3986](https://github.com/$UPSTREAM/pull/3986) by [@smyrgeorge](https://github.com/smyrgeorge)).
- **Convert Negative 4/4** — the Photo ▸ Convert Negative menu entry, the panel and the docs
  ([#5685](https://github.com/$UPSTREAM/pull/5685), by [@manueldeprada](https://github.com/manueldeprada), replacing
  [#3987](https://github.com/$UPSTREAM/pull/3987)).
- [#5624](https://github.com/$UPSTREAM/pull/5624) (by [@manueldeprada](https://github.com/manueldeprada)): a narrow
  measured range no longer converts to black.

In this build the code of these three is upstream's, with our Film Scan names, panel and menu, Zap!, the roll mode and
UnZap! on top.

$up_block### 2. From open upstream pull requests

Parts 2 to 4 of the series by Yorgos S. ([@smyrgeorge](https://github.com/smyrgeorge)), the engine commands and the
Photo menu entry with its panel, with review fixes by Manuel de Prada Corral
([@manueldeprada](https://github.com/manueldeprada)) after the review by [@eliets2](https://github.com/eliets2). Upstream
has since merged them in rebased form (section 1), so this list shows our earlier copies, which this build replaced
with upstream's code where the two differ; part 3's fixes for Auto Sync white balance and Auto Settings are in our own
changes below. Also [#5624](https://github.com/$UPSTREAM/pull/5624) by
[@manueldeprada](https://github.com/manueldeprada) (merged upstream the same way) and
[#4034](https://github.com/$UPSTREAM/pull/4034) (the import review remembers where copies go, still open).

$from_prs
${video_block}### 3. Our own changes ($n_ours commits)

**Keeping parts 2–4 working on the current upstream**

$ours_fix
**Zap!, the Film Scan menu and roll mode**

$ours_zap
**German translations**

$ours_i18n
**This build** (version, branding, release tooling)

$ours_build
### 4. Ideas taken from other work (reimplemented, no code copied)

- [#3623](https://github.com/$UPSTREAM/pull/3623) "LR-EDIT-NEGATIVE" by [@mcalapurge](https://github.com/mcalapurge)
  (closed upstream in favour of the series):
  - its **Roll sync** idea (pool the measurement of several frames, and treat a frame whose film base differs by
    more than 15 % as scanned apart) → our **As One Roll** option of Zap!… ($(short 'as one roll'));
  - measuring the **film base on the rebate or holder anywhere around an uncropped camera scan** → how Zap!
    picks the film base ($(short 'Zap! finds the frame')).
- [Film Lab](https://github.com/smyrgeorge/film-lab) by @smyrgeorge (MIT): the conversion maths, through #2490 (above).

## Not changed

Everything else is LightCraft $BASE as released${up_also}: see its
[release notes](https://github.com/$UPSTREAM/releases/tag/$BASE). The in-app update check asks for newer releases of this build, not for official ones, and only
offers their download page.
EOF
