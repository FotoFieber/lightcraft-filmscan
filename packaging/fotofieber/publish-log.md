# LightCraft Film Scan: release log

One entry per release, check or study, newest first. The procedure is in [publish.md](publish.md).

## 2026-12-21 (release): 0.23.0+filmscan.4, published as v0.23.0-filmscan.4

- Built on `bf31249a4`: upstream `main` up to `a8e39db02` (merges of 2026-12-21, catalog format 27) with our lens PRs
  #6151 and #6176 on top of upstream's new lens refresh, and all fork features (Zap!, video import, Remove Location,
  import remembers). Still no upstream release after v0.23.0, so the tag is `v0.23.0-filmscan.4`.
- Tests: `test.sh` (full corpus, no SAM 3) passed apart from the 17 known failures; 21 tests skipped their checks.
  Linux build and the Windows VM build (`build-windows-vm.sh`, 17 min) were tried by hand, both ok. The Windows ZIP
  attached to the release is GitHub's, not the VM's, and was not tried.
- macOS: the GitHub Mac test (`fotofieber-mactest.yml`, runs 50813400067 and 50818389073) never ran: GitHub did not
  provide a `macos-15` runner and both Mac jobs ended after 15 minutes. Instead the ZIPs were checked on the local
  macOS 26.7.3 Intel VM (`~/clprj/mactest`, `lightcraft-test.sh --reset --run`): signature, both architectures, bundle id,
  CLI, Zap! and export on the CPU and the GPU path (no Metal there, so the GPU path fell back to the CPU), app driven
  over its control port, own settings and library folders; exports identical to Linux (difference 0). Gatekeeper
  rejects the app (not notarized, expected). Not covered: Metal, Apple silicon, the Rust tests on a Mac, hand tests.
- Builds: GitHub macOS and Windows build run 50796263959 (macOS x86_64 took 54 min, slower than before).
- Notes: handwritten "What's new" section (the generated commit list was mostly release tooling); says the Windows and
  macOS ZIPs from GitHub were not tried by hand and what the Mac VM covered.
- Published with `publish.sh v0.23.0`: 12 assets (.deb, macOS app and CLI ZIPs, Windows ZIP, SHA256SUMS, diff, patch
  series, 5 screenshots from 2026-12-04).
- Mac test on GitHub, after publishing: run 50832007483 (`macos-15`, against the published tag) again got no runner.
  Run 50835716167 with `-f runner=macos-15-intel -f tests=false` worked and was green (macOS 15.8.3, x86_64): signature,
  both architectures, bundle id, CLI, Zap! and export, app driven over the control port, own folders; Metal was there
  (Apple Paravirtual device, a virtual GPU). Exports match Linux: CPU identical, GPU at most 1 level off (0.000 % of the
  pixels over 4 levels). Gatekeeper rejects the app (expected). Not covered: Apple silicon, a real Mac GPU, the Rust tests
  (off), hand tests. The release notes were updated with this (`gh release edit`).
- Open: #6151 and #6176 still CHANGES_REQUESTED. For the next Mac test use `macos-15-intel` with `tests=false` when
  `macos-15` gets no runner.

## 2026-12-21 (later): merge of upstream main `a8e39db02` (no release)

- 9 more upstream merges since `11dbd34bc`: DNG import with verified outputs and Restore (#5557, catalog format 27 now),
  Process V20 camera chroma (#3865), #4743. Fork `main` was fast-forwarded to `a8e39db02`.
- Conflicts: `safe_file.rs` (our checked temp-file replace now on upstream's `write_temp`, which also returns the
  handle) and `cmd/convert.rs` (our unused `size_op` dropped, upstream replaced that code). One upstream test fixture
  needed our `duration` field on `Op::SetContent`.
- `test.sh` (full corpus, no SAM 3) on `7dc02b42a`: passed apart from the 17 known failures; 21 tests skipped their
  checks. The filmstrip stack badge test passed again; still listed as known.
- Catalog: format 27 is upstream's; a library opened by this build is upgraded and older builds can't open it.

## 2026-12-21: merge of upstream main `11dbd34bc` (no release)

- Upstream: still no new release (v0.23.0). 232 commits after the last merge. Catalog format is now 26 (Custom Order);
  ours had been 25, so the merge takes upstream's. Lens work moved a lot (#5691 and follow-ups: retry and resume of
  unfinished lens database replacements, relinks, virtual copies); Lens Blur on the GPU (#6332); type roles and spacing
  tokens; Constrain Crop command; Custom Order.
- Convert Negative: nothing new merged. Open: #5782 and #5924 (both CHANGES_REQUESTED, active 12-20), issues #6104,
  #6188, #6209 unchanged.
- Conflicts (13 files, 22 hunks). `lens_refresh.rs` is upstream's file with our remembered choices put on top again
  (`made_with_choices`, `from_choice`, `remembered_in`, now reading the miss part of upstream's pending stamp);
  `lib.rs` takes upstream's `Option<bool>` carry and keeps our video refusal; `prepare.rs` and the CLI render take
  upstream's `limit_quality` (the CLI reads it from the export result's `quality`); `detail.rs` moves our film-base
  `uncropped` into `WindowScope::crop_tool`; `negative.rs`, `compare.rs`, `grid.rs` keep our code on upstream's type
  roles; the import scan keeps `destination_missing` next to `inaccessible`.
- Tests: fmt, clippy, heif, parity, layers, assets, roots, wasm pass. Engine tests: only the known corpus failures
  (raw CR3/RW2 decodes, three `camera_preview`/`files` corpus tests, the xtask version-string test). Two flaky tests
  (`a_replacement_reaches_copies...`, `smart_previews_keep...`) read the lens stamp while another test changed the
  remembered choices; they and the lens tests that came with upstream's replacement queue now take `TEST_LOCK`.
- `test.sh` (full corpus, no SAM 3) on `871d21976`: passed apart from the 17 known failures; 21 tests skipped their
  checks (SAM 3 10, corpus 3, system 3, HEIF 2, fonts 2, GPU 1). No new failure. `tests::filmstrip::filmstrip_stack_badge_expands_and_collapses_the_stack`
  is in the known list but passed this time; left in until it passes again.
- Our PRs #6151 and #6176 are rebased onto `11dbd34bc` and pushed (heads `bbb6e58a8` and `eb7a67792`); CI green on both
  (Windows leg included on #6176), status comments posted, review still CHANGES_REQUESTED. #6151's earlier shard 1
  failure was the Settings scroll test; the fix commit from #6176 is on it now. #2822, #4121 and #4034 are unchanged
  and conflict with main.

## 2026-12-20: analysis of upstream and our integrated PRs (no release)

- Upstream: no new release (v0.23.0 newest, last nightly 2026-12-17). `main` merged up to `91315ff4c` (51 commits after
  the last merge; merge `62f185c30`). Conflicts: `cmd/develop.rs` (upstream moved Paste / Paste from Previous into
  `Session::paste_settings`; the video check `require_developable` is put in front of both calls) and `docs/whats-new.md`.
  Catalog format unchanged by this merge.
- Convert Negative is now complete upstream: #2490, #5617 (2/4), #5661 (3/4), #5685 (4/4), #5775, #5777, #5783 (panel
  controls), #5786 (Crop to Frame), #5787 (convert, sync and measure a roll), #5901 (measure on import), #5920 and #5624.
  Our series copies #3985-#3987 are closed. Still open upstream: #5782 (auto white balance after #5901), #5924 (film
  defects), issue #6104 (Crop to Frame on real camera scans: most get no or a wrong crop; our per-scan numbers are on it),
  #6188, #6209.
- Overlap with ours: upstream has `crop.toFilmFrame` and `develop.negativeRoll`; ours adds Zap! (`negative_zap.rs`,
  `negative_frame.rs`: frame, straightening, crop and film base in one step) and its roll pooling on top of upstream's
  `negative_task` / measurement. Zap! stays the reason for the fork: 143/183/209 of 368 crops within 1/2/4 % against
  16/34/76 for Crop to Frame at `25ce67f7` (the head now in `main`; measured 2026-12-17/18). Nothing of ours became redundant
  yet; the early-taken #5624 and #5661 are in `main`, and no doubled code was found (the merge compiles without
  duplicates).
- Integrated PRs of others, still open and carried only by the fork: #2822 video import (head `99828e02a`,
  CHANGES_REQUESTED, last activity 2026-12-16) with #4121 Remove Location (`a014c252c`, CHANGES_REQUESTED), and #4034
  import review remembers copy choices (`06719278c`, open) with our own additions (a gone folder stays remembered, Copy
  as DNG). Catalog VERSION is the same as upstream's, so a fork library still opens upstream.
- Our own PRs: #6151 (lens list order, head `e0155dae0`) and #6176 (remembered lens choice, head `216ad7be1`), both open,
  CHANGES_REQUESTED, MERGEABLE after the rebase, CI of 2026-12-20 not finished at the time of writing. The reviewer's
  points (focal length from alias names; locked, latest-state writes; a failed Forget reported; smart-preview key
  includes the choices; picker; partial profile after Forget; Settings scroll test) are fixed on the PR branches and
  the same commits are in `filmscan` (`e299530e9`, `132a68e5f`). #4504 (Pillow 13) is merged.
- Fork: `filmscan` holds both lens PRs; the fork's `main` is behind upstream and is synced before each push.
- Risks: `paste_settings` is new upstream code the video check had to be added to; its Sync path still uses our
  `paste_ops`. Two new Settings rows (ours) made a fixed-distance Settings scroll test fail on both the fork and the PR
  branch; the test now scrolls until the fields are visible.

## 2026-12-19: release preparation 0.23.0+filmscan.3 (upstream main of 2026-12-19)

- Upstream: no new release (v0.23.0 newest). `main` merged up to `e82e71c5` (574 commits after the last merge,
  `1fa8a0d4`; merge `022ecca7b`, version `7aeecb837`). The catalog format went from 20 to 23 on upstream's side
  (missing-metadata filters, the start step); a library opened once cannot be opened by an older version, the old
  catalog is kept as `catalog.snap.v20-<seq>`.
- Ours on top: lens profile list order (PR #6151) and a remembered hand choice for lenses a file names only by
  specification (PR #6176, with the fixes for its review and the dropdown showing the remembered profile). Both PRs
  are open on storytold/lightcraft; the fork carries the same commits.
- Conflicts of the merge (14 files): `Cargo.lock` from upstream, `cmd/negative.rs` (upstream's `Reading::apply`, with
  the roll reset put back and the Film Scan label), `lib.rs` (`develop_op_with` refuses videos first), `detail.rs`
  (upstream's `Wipe` with our video card), `filmstrip.rs`, `updates_ui.rs`, and `film_scan_feed.rs` ported to
  upstream's `DialogHost` / `UpdatePromptDialog`. No doubled code found.
- `test.sh` on the merge: passed apart from the 17 known failures. New in the list:
  `olympus_samsung_corpus::compressed_olympus_bodies_are_unsupported_with_embedded_previews` (`crates/raw` is identical
  to `main`; the new craft-libs pin decodes the corpus file the test expects to be refused). The bug-report tests
  expect this repository's issue URL (`UPDATE_APP.repo`).
- Migration checked on a copy of the maintainer's library (91191 photos, 7 albums), then in use with the real one.
- Local Linux build installed as `lightcraft-cn` (previous: `.pre-merge1219.bak`); backups of the library and of the
  settings folder were made before the first start.
- Tried by the maintainer: the local Linux build with the real library. The attached macOS and Windows ZIPs were not
  tried by hand, and no Windows VM build was made this time.
- Packages built from `7aeecb837`: `.deb` SHA256 `b11e4ba4ca63807c00d2c1f4445c04701ed9f3ecbd42234601efd6d491d76d4b`.
- Screenshots are those of 2026-12-04.

## 2026-12-18: release preparation 0.23.0+filmscan.2 (upstream main of 2026-12-17)

- Upstream: no new release (v0.23.0 newest). `main` merged up to `1fa8a0d4` (609 commits after the last merge,
  `3b46b4fc`; merge `c7ee944a2`, format commit `87ed72279`, version `e8f05bab3`). The journal format went from 18 to 20
  on upstream's side (source facts, lens shading, the measurement border).
- New in upstream `main` that touches ours: roll measurement and batch conversion run in the background
  (`negative_task`), `develop.negativeRoll` (Measure Selection as a Roll), the settings group split into Convert
  Negative and Negative Measurement, a preset update keeps its negative groups, Auto Sync sends the crop rectangle
  with its angle, the point pickers moved to `point_pick`, videos' duration in the Info panel.
- Conflicts (16 files). Measurement: upstream's `Pool`/`Frame`/`RollMeasure` taken, our `SampleGrid`, `sample` and
  `measure_samples` (Zap!'s roll) kept on top of them. Settings groups are named Film Scan and Film Scan
  Measurement. `cmd/negative.rs` taken from upstream, with Zap!, UnZap!, the `roll` reset and `edit_develop` put back.
  Doubled code found and removed: `write_atomic_nosync_with` in `safe_file.rs`. Our photo.convertNegative helper was
  dropped for upstream's version (several selected photos).
- `test.sh` on `87ed72279`: passed apart from the 16 known failures; 21 tests skipped their checks. One known failure
  (`filmstrip_stack_badge_expands_and_collapses_the_stack`) passed this time.
- Zap! against upstream's Crop to Frame (#5786, head `25ce67f7b`, still open) on 368 hand-corrected crops, within
  1/2/4 %: Zap! 143/183/209 (unchanged by the merge), Crop to Frame `auto` 16/34/76, `holder` 8/24/59, `picture`
  20/28/46. Our comment is on #5786 (2026-12-18).
- Local Windows build from `87ed72279` (6 min 29 s in the VM); local Linux build installed as `lightcraft-cn`
  (previous: `.pre-merge1217.bak`).
- Tried by the maintainer: the local Linux build and a locally built Windows ZIP (both of the same code). The attached
  macOS and Windows ZIPs were not tried by hand.
- Packages built from `e8f05bab3`: `.deb` SHA256 `b35f3681b67477f68c8033c57ae66a78e78e2e65ae54ebbae8c531297d871327`.
- Screenshots are those of 2026-12-04.

## 2026-12-16: release preparation 0.23.0+filmscan.1 (upstream main of 2026-12-15)

- Upstream: no new release (v0.23.0 newest). `main` merged up to `3b46b4fc` (331 commits after v0.23.0; merge
  `810943ef8`, own fix `7838d24b2`, version `949f6d774`). Catalog format 17, unchanged.
- The Convert Negative series is now in upstream `main`: 2/4 (#5617), 3/4 (#5661), 4/4 (#5685: Photo menu entry, panel,
  docs; not in v0.23.0) and #5624. Open there: #5775, #5777, #5782, #5783, #5787 and #5786 (Crop to Frame).
- Conflicts (32 files): ours kept for the Film Scan names and panel, Zap!, roll mode, UnZap!, video import and the
  README; upstream's `crates/film` (`lib.rs`, `film.rs`) and `pipeline/negative.rs` additions taken; the Map view taken
  from upstream with our Fit to Selected Photos put back. No doubled code found (names checked; the build is clean).
- One fix of our own in the merge: a PSD's unreadable XMP no longer refuses an Original copy with Remove Location, a
  location in it still does (`7838d24b2`); `test.sh` had found it (`remove_location_refuses_original_with_iptc...`).
- `test.sh` on `7838d24b2` (twice): passed apart from the 16 known failures; 21 tests skipped their checks.
- Zap! against upstream's Crop to Frame (#5786) on 368 hand-corrected crops: Zap! 143/183/209 within 1/2/4 %,
  Crop to Frame 23/39/60 on 365. Our comment is on #5786. On the Baden-Baden roll (new truth set `baden`, 12 scans of
  6x6) Zap! alone 6/7/10, as one roll 8/9/12, Crop to Frame 2/4/4. A plateau test for the bottom edge was measured on
  the whole truth set and dropped (net negative).
- Local Windows build from `7838d24b2` (6 min 5 s in the VM); local Linux build installed as `lightcraft-cn`.
- Pushed `filmscan` to `fotofieber` with the user's OK after `gh repo sync` (the global pre-push hook).
- Packages built from `949f6d774`: `.deb` SHA256 `f981c290e2108de6316a6684ad8b22426c5f1329f1715f2394efb8992f5df908`;
  GitHub build run 49709897163 (Windows x64, macOS aarch64 and x86_64, universal): green.
- Tried by the maintainer: the local Linux build and a locally built Windows ZIP (both of the same code). The attached
  macOS and Windows ZIPs were not tried by hand.
- Screenshots are those of 2026-12-04.

## 2026-12-14: published 0.23.0+filmscan (upstream v0.23.0 and main of 2026-12-14)

- `v0.23.0-filmscan` at `7420b972`; all packages built from `6f99cf6c` (the later commit only changes the release
  notes script). Upstream `main` up to `aa58e078`. Catalog format 17, unchanged.
- Contents as in the local build below.
- Tried by the maintainer: the local Linux build and a locally built Windows ZIP. The attached ZIPs were not tried by
  hand.
- macOS test workflow (run 49223503372, macos-15 on Apple silicon): Rust tests, app and command-line checks and the
  comparison with Linux passed; Gatekeeper rejects the unsigned app, as expected.
- Screenshots are those of 2026-12-04.
- Upstream had 6 commits after `aa58e078` when the builds started (among them #3671 and #5660); not included.

## 2026-12-14: local build 0.23.0+filmscan (upstream v0.23.0 and main of 2026-12-14), not published

- Upstream: v0.23.0 (2026-12-13). `main` merged up to `aa58e078` (`d20f77f85`). Catalog format 17 on both sides.
- The series: 2/4 is merged as #5617 (@manueldeprada, commits by @smyrgeorge; replaces #3985), without commands or a menu.
  3/4 is open as #5661 (`8ff2bbfe`, replaces #3986); 4/4 is still #3987 (`a9d3c229`) and is to be stacked on #5661.
  #3623 was closed; @mcalapurge offers its film-base detection as a small PR (branch `film-base-detection`, overlaps Zap!).
- Taken in ahead of upstream: open PR #5624 (`ef1920a2`, a narrow measured range no longer converts to black), and from
  #5661 the positive for Auto Sync white balance and Auto Settings (`bdfcef070`, our own two changes and tests).
- Conflicts: `negative.rs` (their `Pixels` on top of our kept conversions, our balance rule for a picked gray point and
  measurement functions), `settings.rs`, `lib.rs`, tests. Git also added several things twice without a conflict (the
  Negative section, a JSON block, two tests); removed. New upstream tests needed our `duration` field.
- `test.sh` on `bdfcef070`: the known failures plus two corpus tests in `camera_preview`, which fail the same way on a
  clean `origin/main` and are now listed. 18 tests skipped their checks. All other steps passed.
- Six London scans converted with filmscan.17 and opened in this build: at most 1 level of difference. Converted anew
  they differ by up to 40 levels; the measurement is the same, the process version is 19 instead of 18.
- Local build installed as `lightcraft-cn` (previous: `.filmscan17.bak`); awaiting the maintainer's test. Not pushed.

## 2026-12-13: published 0.22.0+filmscan.17 (upstream main of 2026-12-13)

- `v0.22.0-filmscan.17` from `ba369939`; upstream `main` up to `f9f88922`. Catalog format 16 -> 17.
- New of our own: the import review remembers Copy as DNG; Window > Map > Fit to Selected Photos.
- `test.sh` at `987f5c2f`: passed apart from 14 known failures, 18 tests skipped (mostly SAM 3).
  `filmstrip_stack_badge...` passed this time; kept in the list, it is flaky.
- Tried by the maintainer: the local Linux build and a locally built Windows ZIP. The attached macOS and Windows ZIPs
  were not tried by hand, and the macOS test workflow was not run.
- Screenshots are those of 2026-12-04.

## 2026-12-12: release preparation 0.22.0+filmscan.16 (upstream main of 2026-12-12)

- Upstream: no new release (v0.22.0 newest). `main` merged (`02b4d1c99`, 194 commits after filmscan.15): Channel Mixer,
  process V18 (Whites and parametric curve fitted to Lightroom, hue-preserving tone curves), Waveform channels, smooth loupe
  in big libraries, a too-big file fails its own import only, restart on a lost GPU device, export name fixes, read limits.
- Conflicts: menus, tool cursor and state (their `mixerPicker` beside our `negBase`/`negGray`), the pickers' shared
  `sample_point` (now samples the positive of a negative), 22 settings groups, `README.md` (ours kept).
- PR #4034 still open upstream; our merge of it stays.
- `test.sh`: two upstream test problems. The face model tests shared a temp folder (fixed here, `506a78ada`). The filmstrip
  stack badge test is flaky on clean `origin/main` too (3 of 25), now listed; the waveform test is fixed upstream and
  unlisted. The script was not run again after the list changed; only tooling and the version changed since.
- New: `build-windows-vm.sh` (local Windows build). The user tried that build and found it good.
- `.deb` SHA256 `e252c6c0f98ace2ce7edf4aa274335d0e906f60707773b10337c5b06718321bc`, built from `339bd974f`.
- Published 2026-12-12 as `v0.22.0-filmscan.16` from `ab4fd6928`, with .deb, macOS (universal and CLI) and Windows. GitHub
  build run 48933240485 and macOS test run 48939353554 green. The attached ZIPs and the macOS app were not tried by hand.

## 2026-12-11: release preparation 0.22.0+filmscan.15 (upstream main of 2026-12-11, import review remembers where copies go)

- Upstream: no new release (v0.22.0 newest). `main` merged (`9257d38c3`, 112 commits after filmscan.14): Lightroom-style crop
  canvas (opt-in), several scopes as tabs under the histogram, zoom to 1600 %, Lens Blur under Auto Sync and presets,
  export names that differ only in case or Unicode form never replace each other, Keyword List builds only visible rows,
  bounded Lightroom catalog reading. Catalog format unchanged.
- Conflicts: the export code (upstream replaced the `exists` callback by `Disk`; our Original copy and check hooks of the
  video import now take a `Disk` too), `panels/detail.rs` (their wipe and crop code, our uncropped view for film-base picks),
  and two new `Op::SetContent` sites that needed our `duration` field.
- Open upstream PR #4034 (import review remembers destination, folder structure and names per library) merged in
  (`d2758321f`, `CONFLICTING` upstream, so resolved here: our scan `listed` beside its `destination_missing`). Reviewer finding
  fixed locally: a remembered folder that was gone when the review opened is no longer forgotten on confirming
  (`ImportDialog::destination_gone`, test `a_gone_destination_stays_remembered_when_the_import_is_confirmed`). Not posted
  upstream. The user tested the prefill in the local build.
- `test.sh` on `d2758321f`: only the 14 known failures; 18 tests skipped their checks; the flaky waveform test passed this
  time and stays listed. `.deb` SHA256 `ff3dc1e9e14c8888b9ee5aaf050caccd4be4121873e8c141cc36f642bbecd5d5`, built from `38003f915`.
- Published 2026-12-12 as `v0.22.0-filmscan.15` from `e61976090`, with .deb, macOS (universal and CLI) and Windows. macOS test
  run 48840406008 green after one rerun of two jobs GitHub had cancelled. Windows and macOS builds not tried by hand.

## 2026-12-11: release preparation 0.22.0+filmscan.14 (upstream main of 2026-12-10)

- Upstream: no new release (v0.22.0 newest). `main` merged (`df1bde850`, 121 commits after filmscan.13): HDR merge of JPEG
  brackets (#4853/#4854), PQ/HLG PNG and HEIF decoded as linear light, a luma waveform and a scope menu on the histogram
  (#5358), XMP rejects written as rating -1, import review thumbnails, folder-scan file sizes, lens profile messages, the
  scrolling tool strip (#4711), Coolpix two-field NEFs. Catalog format unchanged.
- Conflicts: `panels/strip.rs` (upstream split the strip into a top and a bottom group; our Film Scan button went into the
  top group, `TOP_H` counts ten buttons, the strip test indexes moved by one) and `cmd/query.rs` (our video metadata rows kept
  next to upstream's `scope_query`).
- `test.sh` on `df1bde850`: 14 known failures, plus two new: the strip test (ours, fixed in `286ad8afc`) and
  `tests::waveform::the_waveform_and_the_vectorscope_replace_each_other`, which also fails on a clean `origin/main`
  (1 of 3 runs with fonts; the scope measurement thread races the switch), now in `known-test-failures.txt`. 18 tests
  skipped their checks. fmt, clippy, heif, parity, layers, assets, roots and wasm passed. After the two fixes only the
  strip tests were run again.
- `.deb` SHA256 `df4323d53f25d8338d4d812947af2f851e97f3ab8f27086abfcf2c27c21bad6a`, built from `HEAD` (`Version 0.22.0+filmscan.14`).
- Pushing: the pre-push hook blocked 43 upstream commits with agent trailers until `gh repo sync -b main` ran (user's OK,
  2026-12-11); `filmscan` pushed at `99787aa1c`.
- Open: GitHub build for Windows and macOS, notes, user's OK, publish.

## 2026-12-10: release preparation 0.22.0+filmscan.13 (Zap! film base and crop on full-frame scans)

- Upstream: no new release (v0.22.0 newest). `main` merged (`b5ec448b8`, 34 commits: vectorscope, offline originals mark,
  import/export fixes, Synchronize Folder); catalog format 16 on `main` and here (15 in filmscan.12). #3985 `2404f941`,
  #3986 `a529bdb2`, #3987 `a9d3c229` unchanged, open; #2822 `3f798f98` (moved since filmscan.12, `CONFLICTING`) and #4121
  `aa7a44a0` open, changes requested; #4504 and #5157 open. The new upstream export tests (#5331) call `place` with
  `Exported`; ours takes `Ran` (video import), so the two calls are wrapped.
- Ours: Zap! reads the film base from the margin at the film's long edges at full size (`8e63413b0`) and starts the crop
  behind that margin on both sides (`2be100c21`), checked on the Lucky200 roll against the user's corrected XMPs: crops
  within 2 % 8 → 10 of 10, 07101 found; all 365 truth crops within 1 % 132 → 142, within 2 % 174 → 182; one frame of
  the 2026-11-14 roll got worse (`101705`, top edge 0.022 → 0.041). Runtime unchanged (about 0.5 ms). The 07096 angle is open.
- `test.sh` on `43e1cd047`: 14 known failures; 18 tests skipped their checks; fmt, clippy, heif, parity, layers, assets,
  roots, wasm, `gpu_matches_cpu` and Zap! on real scans passed. The user tested the local build and found it good.
- `.deb` SHA256 `9601d181ea3cea164acc658a004d3d9200062c598d0f338d063aa4eb2e80298b`, built from `43e1cd047`.
- Open: push `filmscan` to the fork and run the GitHub build for Windows and macOS, test them, notes check, publish.

## 2026-12-09: release preparation 0.22.0+filmscan.12 (everything since filmscan.5, with video import)

- Upstream: no new release (v0.22.0 newest). `main` merged twice today (`61da62674`, then `433c2bc38` with "Keep texture
  when luminance noise-reduction contrast is raised"); catalog format 15 on `main` and here (14 in v0.22.0).
  #3985 `2404f941`, #3986 `a529bdb2`, #3987 `a9d3c229` unchanged, open; #3623 is now closed; #2822 `9eb9206cf` and #4121
  `aa7a44a06` open, changes requested; #5157 and our #4504 open. Fix branches `cr-2-pipeline` `f84a8499`,
  `cr-3-engine` `4c800191`, `cr-4-panel` `bc02c044` unchanged.
- Decisions (user, 2026-12-09): the release includes the video import (credited to d-rouge, no playback, no poster
  frame); the "ArtCraft Launcher" texts for agents stay as they are; the new upstream commit is taken in.
- `test.sh` on `f7553b38e`: 14 known failures, plus `filmstrip_stack_badge_expands_and_collapses_the_stack` (known
  timing flake, passed 5 of 5 alone). 18 tests skipped their checks. fmt, clippy, heif, parity, layers, assets, roots,
  wasm, `gpu_matches_cpu` and Zap! on real scans passed.
- `release-notes.sh` credits the video commits by author (section 2b) and no longer claims what was tried.
- `.deb` SHA256 `2455d00818ae93ce6d45b649a1224a663e26552afd0ab860a6e4f564fd9b9f63`, built from `c9656c4dc`.

## 2026-12-09: local build 0.22.0+filmscan.11 (upstream main)

- Upstream `main` merged (`61da62674`, 200 commits, no new release tag, catalog unchanged). `LOOK_VERSION` 31→32 and
  `RENDER_CACHE_VERSION` 92→93, so previews are rendered again. Four conflicts:
  - `panels/detail.rs`: upstream's `render_size` taken; our `uncropped` (film base picking) kept.
  - `README.md`, `docs/web.md`: ours. `docs/parity-checklist.md`: ours plus upstream's export `rights`.
- Convert Negative PR heads were not re-checked this round.
- `test.sh`: 14 known failures. One more, `tests::face_models::detect_replaces_only_earlier_detections_and_is_one_undo_step`,
  passed 5 of 5 runs alone (also failed under load last time). 18 tests skipped their checks. Two tests listed as known
  passed again and were removed from the list.
- Checked: release `lightcraft-cli snapshot --demo`. Not tried: the window itself, real scans by hand, Mac and Windows.
- Installed as `lightcraft-cn` (previous: `.0220-10.bak`). No `.deb`. Not pushed, not published.

## 2026-12-08: local build 0.22.0+filmscan.10 (videos refuse develop edits; upstream main)

- Upstream `main` merged (`b85f17af5`, 177 commits, no new release tag, catalog format still 15). Two conflicts:
  - `cmd/develop.rs`: upstream rewrote the `develop.auto` loop; our negative inversion before Auto Tone is kept in it.
  - `panels/grid.rs`: upstream's `thumb_failure` taken, beside our video tile.
- Fix: `develop.set` and the other develop commands accepted a video and only marked it edited (reported on #2822;
  reproduced on `.9`). Commands that target only videos now fail with "a video can't be developed yet", a mixed
  selection leaves the videos out, and the develop tools show a note. Reset still works. `set_develop` itself is
  unchanged, so what a catalog already holds (e.g. from a Lightroom import) stays writable. Nothing posted upstream.
- `test.sh --offline`: fmt and clippy pass. 14 known failures. One more,
  `tests::face_models::detect_replaces_only_earlier_detections_and_is_one_undo_step`, passed 5 of 5 runs alone
  (fails under load). Two tests listed as known passed (`corpus_raf_colour_and_white_balance`,
  `nikon_and_fujifilm_bodies_decode_like_the_camera_jpeg`): check and remove. 18 tests skipped their checks.
- Checked with the packaged `lightcraft-cli`: `develop.set` on a clip is refused, the clip stays unedited, and a
  headless screenshot shows the note. Not tried: the window itself, Mac and Windows.
- `.deb` SHA256 `1bd04ddc2e863ac697dd6da1635b59353d48b3e558a7f41583584620dd79ca2a`, built from `d82eb877d`.
- Not pushed, not published.

## 2026-12-07: local build 0.22.0+filmscan.9 (video import)

**Upstream**
- No new release: v0.22.0 is still the newest (only nightlies after it). `main` is 57 commits past the `a5e1f1bd9` we
  merged for `.8`; a trial merge has no conflicts, and nothing changed in `crates/film`, `Cargo` or the update dialog
  beyond five lines in the root `Cargo.toml`. **Not merged this round.** `main` still has catalog format 15.
- Convert Negative is still not in `main`. Heads unchanged: #3985 `2404f941`, #3986 `a529bdb2`, #3987 `a9d3c229`,
  #3623 `b0797a9b` (all open, conflicting); fix branches `cr-2-pipeline` `f84a8499`, `cr-3-engine` `4c800191`,
  `cr-4-panel` `bc02c044`. #5157 (update dialog) is still open.
- Video: #2822 (d-rouge, MP4/MOV/M4V import and cataloguing, no playback) head `9eb9206cf`, open, conflicting,
  changes requested, no new comments since 2026-11-26. It depends on #4121 (Remove Location check), head `aa7a44a06`,
  open, mergeable, changes requested; on 2026-12-04 its author moved the XMP parser into craft-metadata (our pin
  `b2d2a1e` already has it) and cut the PR to six files. Related, not taken in: #4514 (poster frames), #4515 (playback).

**What we took in:** #2822 and the reworked #4121 (merge commits `59ed38492`, `6578dd694`). Conflicts in ten files
(catalog journal/safe_file, media session, filmstrip, compare, widgets, three docs); `filmstrip.rs` was taken from us and
the video tile and duration badge put back by hand. Differences from upstream's PRs:
- The catalog format stays **15**. #2822 numbers its one change (`Op::SetContent.duration`, written only when a clip is
  reloaded) as 15, which `main` gave to the denoiser. It is an optional field: a build that doesn't know it ignores it
  and keeps the old duration, so libraries open both ways. Checked on a scratch library with a build of `origin/main`.
  The rule "bump for every new field" in the journal docs is not followed here; the field's comment says so.
- `crates/meta/src/video.rs` is adapted to #4121's `parse_xmp_inventory`, and it checks the place properties of a
  clip's XMP itself (`names_place`): the inventory path registers no `lc` namespace, so `lc:location` under another
  prefix was not seen (a test of #2822 failed on it). `quick-xml` stays a dependency of `crates/meta` because `video.rs`
  uses it; #4121 removed it. Not reported upstream (the user chose to wait).

**Testing:** `test.sh --offline` (the VM off): passed apart from the 16 known failures; skipped
without a check still 18, the same causes as `.8` (3 of them corpus files that `--offline` does not fetch). The "GPU
renders match the CPU" and "Zap! on real scans" sections printed nothing, so they are not confirmed by this run. A video
imported in the CLI shows its duration and size; the user tried the local build (installed as `lightcraft-cn`, previous
`.video-2822-v1.bak`) with a real video; they did not report what they saw beyond that. Version set to `.9` and `cargo xtask parity --write` run
afterwards (summary recounted); the code is the tested code.

**Upstream `main` merged afterwards** (`3cb89c4e9`, 57 commits, no conflicts, catalog format still 15). It brings
"agents in the open window" (#4157 and the work around it) and #5130 (a library with an unknown layout is refused before
anything is written; the user's library has none). `test.sh --offline` on the merged tree: apart from the known
failures two tests failed that pass alone (`face_models::detect_replaces_only_earlier_detections_and_is_one_undo_step`,
`filmstrip::filmstrip_stack_badge_expands_and_collapses_the_stack`); two more full runs of the engine and UI tests
failed on other, different tests each time (`smart_previews_from_an_older_look_fit_are_refreshed` and a GPU test once,
nothing but the two known corpus tests the second time). Not repeated on a plain `filmscan`, so "unstable under load" is a
reading, not proven.

**Agents in the open window, tried on a build of the merged tree** (scratch settings and library; the flag by
`CRAFT_FLAGS` and the launcher list by `CRAFT_MCP_DIR`, then the flag from `~/.config/ArtCraft/flags.toml`): off without
the flag; the flag alone changes nothing; flag plus a list naming `lightcraft` opens a free loopback port, writes
`agent-connection.json` and an owner-only token file, and a request without sign-in is refused; taking the list away
stops the server within seconds, putting it back starts it again on a new port. The Film Scan app id still reacts to the
entry `lightcraft`; two instances got two ports. `lightcraft-cli mcp` found the window (26 tools, including the UI ones).
Library lock: one program per library. A headless `lightcraft-cli run --library` on a library the window has is refused
with the owner's process id, `mcp --headless --library` holds the lock, a plain `mcp` with the window closed holds none,
a killed app leaves `catalog.lock.owner` but frees the lock, and a second window on the same library reports it as
already open (and still served agents, without a library). With the window closed the CLI starts the app next to it in
1.5 s, and the app keeps the caller's settings folder and library. The folders on the settings page are not enforced.
New page `docs/howto-enable-agents.md`, pointed to from `README-package.md`. The ArtCraft Launcher itself was not tried:
its list was written by hand. The flag file `~/.config/ArtCraft/flags.toml` was created on the user's machine at their
request (the file is shared by every Craft app there).

**Not done:** macOS and Windows builds of this source, the Mac tests, the test with a copy of a real `filmscan.5`
library with videos, screenshots, notes.

**Recommendation:** release `.9` only with everything since `filmscan.5` (about 65 commits: `.6` to `.8` and the video
import), say in the notes that the video code comes from two open upstream PRs and that there is no playback and no
poster frame, and push for the GitHub builds only after the user agrees.

## 2026-12-06: local build 0.22.0+filmscan.8

**Upstream**
- Merged `main` `a5e1f1bd9` (17 commits after `919f4b713`): the macOS app now carries `lightcraft-cli` (#5142), fixes to
  forgetting local raws (#4255), folder sync (#4979) and raws on the web (#4017), MCP argument checks.
- Nothing in `crates/film`, `render.rs`, the update dialog or `Cargo` changed upstream. #3985-#3987 and #3623 are
  unchanged and still conflict; no new release (v0.22.0 is the newest). Open upstream PR #5157 rebuilds the update
  dialog we customised (`film_scan_feed.rs`): expect a conflict when it merges.

**Merge:** no conflicts. `rustls-rustcrypto` is still 0.1.0-pre.0.

**Packaging:** `build-macos.sh` removes the `lightcraft-cli` that upstream's `package.sh` now puts into the app: our
command-line tool is its own ZIP, and a program with the official name inside our app would mislead. Not tried on a
Mac yet.

**Testing:** `test.sh` ran with the VM off (24 minutes) and passed apart from the 16 known failures; skipped-without-check
still 18 (same causes as on `.7`). Installed as `lightcraft-cn` (previous: `.0220-7.bak`); the user's test: runs well.
Pushed `filmscan` (`febeb7503`) to the fork after syncing its `main` (the pre-push hook blocks upstream commits with an
agent trailer that the fork lacks); macOS and Windows builds started on GitHub, no release.

**GitHub builds and Mac/Windows tests (run 47621441675, from `febeb7503`, no release):** the first run failed on a
network error in `upload-artifact` (not our code); the rerun of the failed jobs passed. The macOS app holds only
`MacOS/LightCraft`: `build-macos.sh` drops the CLI upstream now puts into the app. Mac test on GitHub Macs
(2026-12-06): Apple silicon all green including the Rust tests; Intel app test and comparison with Linux green, its
Rust-tests job was cancelled after 2 hours (nothing red). By the user: the Windows build is ok (VM `win11`); the Mac app
runs (VM `macos15`, macOS 26.7.3 on x86_64, ZIP copied with scp, quarantine flag set by hand). What was tried in the Mac
VM beyond starting the app was not reported. Before a release, build again: `README-package.md` changed after this build.

**Third-party report (storytold/lightcraft#5108):** a Mac user got the `filmscan.5` app to run and likes the
conversion; they could not open the library of the official 0.22.0. The catalog format is 15 here, 14 in v0.22.0:
this build upgrades an older library, and the official app refuses a newer one. Warned in the reply, README,
`README-package.md` and the release notes; the `filmscan.5` notes got the warning and links on the file names.

## 2026-12-05: test data and test script (no build)

- Added `test.sh`: it fetches the pinned corpus (14 GB) and YuNet, runs ci and our own checks, and compares failures
  with `known-test-failures.txt`.
- On `0.22.0+filmscan.7` the tests that pass without running their checks went from 173 to 18 (SAM 3 10, files with no
  downloader 3, Cyrillic fonts 2, system 2, GPU 1). The full run took 13 minutes.
- With the corpus, 15 tests fail besides the version test, in RAW code we do not change: 13 are in upstream issues
  (#4158, #4159, #4160, #4469); no issue was found for `corpus_panasonic_encodings` and
  `coverage_sweep_sensor_decodes_are_pinned`. Not run on a plain upstream checkout.
- parity, layers, assets, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.

## 2026-12-05: local build 0.22.0+filmscan.7

**Upstream**
- Merged `main` `919f4b713` (4 commits after `4ca15d3a`): MCP photo resources and structured image metadata (#5046),
  MCP command tools announced on `--connect`, `xtask ci --lint` and test shards (#5095) with the matching CI change.
- No new comments by others on #1346, #3985-#3987, #3623, #4504 or #5108; the series and fix branch heads are unchanged.

**Merge:** no conflicts.

**Testing**
- `cargo xtask ci` on Linux: fmt, clippy and heif passed; 8402 tests passed, the known version test failed.
  173 tests passed without running their checks.
- parity, layers, assets, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.
- Installed as `~/.local/bin/lightcraft-cn`; not yet tried by the maintainer. Windows and macOS not built.

## 2026-12-04: local build 0.22.0+filmscan.6

**Upstream**
- Merged `main` `4ca15d3a` (29 commits after `6c544331`): the startup update check can be turned off (#3171), an
  "Originals and copies" filter (#5029), several Lightroom catalogs at once (#4704), undated Lightroom photos import
  again (#5001), faster GPU blur, panorama matching and previews, Nikon D750/D780/D90 profiles (#2093), stricter MCP
  argument checks. No release after `v0.22.0`. Nothing touches the negative code.
- #3985-#3987 (`2404f941`, `a529bdb2`, `a9d3c229`) and #3623 (`b0797a9b`) are open, heads unchanged. On 2026-11-28
  @manueldeprada asked for access to @smyrgeorge's fork. `manueldeprada/cr-2-main` (`7f35cad5`) is `cr-2-pipeline`
  with an older `main` merged in; nothing to take in.
- Issue #1346: the film digitization proposal was edited on 2026-12-04. No maintainer decision.
- New issue #5108: a user asks how to convert B&W negatives. We replied on 2026-12-05, pointing to this build.
- Our #4504 is approved, not merged.

**Merge:** two conflicts: `README.md` (kept ours; upstream's FreeBSD and web download tables stay out) and
`crates/ui-egui/src/menus/run.rs` (their catalog list helper beside our Convert Negative command). The parity summary
was regenerated. The new "Check for updates at start" setting and `--no-update-check` also gate our update check,
which runs through the same updater. Catalog format unchanged.

**Testing**
- `cargo xtask ci` on Linux: fmt, clippy and heif passed; 8383 tests passed, the known version test failed.
  173 tests passed without running their checks (no corpus or model files).
- parity, layers, assets, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.
- Installed as `~/.local/bin/lightcraft-cn`; not yet tried by the maintainer. Windows and macOS not built.

**Recommendation:** no release yet; nothing new for film scans.

## 2026-12-04: v0.22.0-filmscan.5

**Published** from `ccf3499c` (packages built from `a5a4c7d1`; only the release tooling differs): .deb, Windows and
macOS ZIPs, diff, patch series, SHA256SUMS and five screenshots.

Released on the maintainer's word the same day as the local build below; upstream had not moved since.

- Packages built from `a5a4c7d1`: .deb, Windows and macOS ZIPs. The synthetic HEIC file renders with the .deb's
  command-line tool.
- Mac app test passed on Apple silicon (run 47255038549) and Intel (run 47255041811), without the Rust tests.
- The Windows build was not tried.

## 2026-12-04: local build 0.22.0+filmscan.5

**Upstream**
- Merged `main` `6c544331`: the Map view with geotagging (#4243), process V17 for Apple ProRAW (#4196), the GPU
  warm-up wait on quit (#5033), the Library sidebar (#5035), "No label" in the filter bar (#5055). No release after
  `v0.22.0`.
- Convert Negative is not in `main`. #3985-#3987 (`2404f941`, `a529bdb2`, `a9d3c229`) and #3623 (`b0797a9b`) are open
  and conflicting, heads unchanged; a rebase of #3985 was asked for on 2026-12-03.
- Issue #1346: a user (2026-12-03) asks for a film digitization workflow. We lack flat-field correction, a colour
  chart reference frame per roll and a saved calibration per scanning setup. No maintainer decision.
- Our #4504 (Pillow 13.0.0) is approved, not merged.

**Merge:** four conflicts, all both-sides: `apps/lightcraft/src/tests.rs` (their quit tests beside our app id test),
`crates/ui-egui/src/icons.rs` (`MapPin` beside `FilmNegative`), `docs/gaps.md` (both history rows),
`docs/parity-checklist.md` (summary regenerated with `cargo xtask parity --write`).

**HEIC/HEIF:** all three release build commands already had the feature, and the `.4` packages contain the decoder.
A synthetic HEIC file renders with the `.4` `.deb`'s command-line tool and with this build's; Windows and macOS were
not run. `publish.sh` now stops if a build command loses the feature, and the notes say every package has it.

**Testing**
- `cargo xtask ci` on Linux: fmt, clippy and heif passed; two tests failed: the known version test and
  `filmstrip_stack_badge_expands_and_collapses_the_stack`. The latter is an upstream timing fault: a second click
  within egui's double-click time is ignored. Forced early it fails 20 of 20 runs, after half a second 0 of 20.
- parity, layers, assets, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.
- Catalog format stays 15. Installed as `~/.local/bin/lightcraft-cn`; not yet tried by the maintainer.

**Recommendation:** try it locally; no release yet. The Map view and V17 are new.

## 2026-12-03: v0.22.0-filmscan.4

**Published** from `b1aa500c` (packages built from `6fd708d7`; only the release tooling differs): .deb, Windows and
macOS ZIPs, diff, patch series, SHA256SUMS and five screenshots.

**Upstream**
- Merged `main` `57de0abe`: the UI port to the Craft framework (#4750) and what came in before it since `c1f2cf66`.
  No release after `v0.22.0`. `10b363c53` (#5033, wait for a GPU warm-up when quitting) came after the build was
  tested and is not in it.
- Convert Negative is still not in `main`. #3985-#3987 (`2404f941`, `a529bdb2`, `a9d3c229`) and #3623 (`b0797a9b`)
  are open and conflicting, heads unchanged; so are `manueldeprada/cr-2-pipeline` (`f84a8499`), `cr-3-engine`
  (`4c800191`) and `cr-4-panel` (`bc02c044`). On 2026-12-03 a reviewer asked for a rebase of #3985.

**Compared with `filmscan`: our parts moved to the new framework**
- The Film Scan panel, the Zap! dialog and "Then Zap!" in Import use the framework's dropdowns and checkboxes.
- The panel's Zap! lists have captions and fold away, closed by default; Zap! and UnZap! stay visible.
- About uses the framework's dialog, without the ArtCraft and Discord links.

**Testing**
- `cargo xtask ci` on Linux: fmt, clippy, heif and the tests passed except the known version test; parity, layers,
  assets, roots and wasm were run one by one and passed. `gpu_matches_cpu` and Zap! on the London scans passed.
- Without the corpus and model files, 170 tests passed without running their checks.
- UI tests need `LC_ALL=C`: seven number-field tests fail under `de_DE`, on plain upstream too.
- `import_copy_with_a_backup_folder` (upstream) fails when the machine is slow: its toast expires before the test
  reads it. `preview_limit::in_the_loupe::a_drag_*` fails now and then under full load and passes alone.
- The maintainer ran the local Linux build and says it works well. The Windows build was not tried.
- Mac app test of the packages built from `6fd708d7` passed on Apple silicon (run 47120738095) and Intel (run
  47120742789), without the Rust tests.

**Size:** the program grew by about 32 MB without symbols, mostly `craft_ui_contract` generics. The local build of
`.3` had been built without the craft-fonts; the published packages had them.

**Recommendation:** release.

## 2026-12-02: v0.22.0-filmscan.3

**Upstream**
- Merged `main` `c1f2cf66`: nine pull requests after `746a147b`. No release after `v0.22.0`.
  - Per-photo denoiser choice, remembered in the photo's settings (#4905).
  - Panorama verification with a report of the omitted photos (#2492).
  - The panic log lives in the settings folder; an empty or relative `HOME`, `APPDATA` or `XDG_CONFIG_HOME` is
    ignored (#2633, issue #2572).
  - Import: optional backup copy (#4847); same capture time for a selection (#4206); rating filter `=`/`<=` 0 stars
    (#3433); Tone Curve input histogram (#2531); Language and catalog choice as dropdowns (#4890); camera look
    refuses a fitted matrix led by another channel (#3992).
- Convert Negative is still not in `main`; #3985-#3987 and #3623 were not looked at again this round.

**Merge:** three conflicts, all both-sides: `crates/develop/src/lib.rs` (their denoise fields beside our `negative`
block), `crates/engine/src/config.rs` (their fully-qualified-path check with our Film Scan folder names; our test
now uses `C:/roaming`), `crates/ui-egui/src/dialogs/import.rs` (our `zap` beside their `backup`). `Cargo.lock` keeps
`rustls-rustcrypto 0.1.0-pre.0`.

**Testing**
- Tests of `develop`, `engine`, `pipeline`, `film`, `mcp` and `ui-egui` on Linux. Under full load two engine tests
  failed once each (`smart_previews_from_an_older_look_fit_are_refreshed`,
  `changing_photo_pin_rejects_a_previous_model_job_in_flight`); with `--test-threads=4` all 2079 passed.
- `i18n::source_strings_use_paintable_symbols` fails without `CRAFT_FONTS_DIR` (upstream strings with `▸`).
- Not run: the GPU tests, the full `cargo xtask ci`.
- The maintainer ran the local Linux build and says it works.

**Push:** the global pre-push hook rejected the merge because upstream commits carry agent trailers. The fork's
`main` was synced to upstream (`gh repo sync`, fast-forward), then `filmscan` could be pushed.

## 2026-11-30: v0.22.0-filmscan.2

**Published** from `2e35a1ba` (packages built from `a8e1bd40`; only the release notes tooling differs): .deb, Windows
and macOS ZIPs, diff, patch series, SHA256SUMS and five screenshots. The successor of `v0.22.0-filmscan`.

**Contents:** upstream `main` up to `746a147b`; our own download-only update prompt. See the two entries below.

**Testing**
- fmt, clippy, layers, assets, parity, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.
- Tests of the workspace on Linux: 6878 passed, 2 failed, the GPU memory test left out. One failure is the known version
  test; `smart_previews_from_an_older_look_fit_are_refreshed` passed three times on its own.
- The .deb's command-line tool reports `0.22.0+filmscan.2` and zaps the synthetic negatives.
- The maintainer ran the local Linux build. The Windows build was not tried.
- Mac test on Intel (run 46469410252): all app checks ok, CPU exports identical to Linux, GPU within 1 level. The Rust
  tests have no result: after about 96 minutes GitHub lost contact with the runner.
- No Apple silicon run: three runs got no runner (46466226745, 46469406264, 46479202435).
- The downloaded packages match SHA256SUMS. A local build with the previous version pretended is offered
  `0.22.0-filmscan.2` with "Download", its own version nothing.

## 2026-11-30: local build 0.22.0+filmscan.2 (not published)

**Upstream**
- Merged `main` `746a147b`: six commits after the `v0.22.0` base. The desktop app's nightly profile handling moved
  to `craft-nightly` (new dependency from craft-libs); the rest is nightly CI and Linux packaging. No release after
  `v0.22.0`. Merged without conflicts.
- Convert Negative is not in `main`. #3985-#3987 (`2404f941`, `a529bdb2`, `a9d3c229`) and #3623 are open, conflicting,
  heads unchanged. On 2026-11-25 @smyrgeorge allowed @manueldeprada to take the series on; @manueldeprada cannot push
  to those branches yet. The new `manueldeprada/cr-2-main` holds the same patches as `cr-2-pipeline`, rebased: nothing
  to take in.
- To watch: #4866 replaces `▸` with `→` in interface strings; our menu path texts may need the same.
- `nightly.yml` now runs daily at 04:00 UTC. Its jobs require the upstream repository, so on the fork they are skipped.

**Testing**
- fmt, clippy and tests of the desktop app (130 passed), layers, assets and roots passed. No full ci: only the
  desktop app's code changed.
- The release build starts with a scratch library and settings folder, renders on the GPU and opens the control port.
- Installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing pushed.

**Recommendation:** no release for this alone; it changes nothing for users of a stable build.

## 2026-11-29: local build 0.22.0+filmscan.1 (not published)

**What**
- The update prompt is opened by our own code and only offers the download page; craft-update runs the check and hears
  of no release, so it cannot install. This closes the "Open" item of the entry below, from the next release on.
- Installed as `~/.local/bin/lightcraft-cn`. Not pushed.

**Testing**
- fmt, clippy (ui-egui, desktop app), the ui-egui tests, wasm and layers passed; no full ci.
- Release build run from a loose folder: a pretended `.17` is offered `0.22.0-filmscan` with "Download", its own
  version nothing.

## 2026-11-29: v0.22.0-filmscan

**Published** from `d64d71f1` (packages built from `4d6db30d`; only the release notes tooling differs): .deb, Windows
and macOS ZIPs, diff, patch series, SHA256SUMS and five new screenshots. The successor of `.17`.

**Contents:** upstream `v0.22.0`; the update check asks this fork's releases. See the entry below.

**Testing**
- The checks in the entry below.
- The maintainer tested the Windows build.
- Mac test on Apple silicon (run 46225509210): all app checks ok, CPU exports identical to Linux, GPU within 1 level,
  4889 tests passed, 0 failed (the GPU memory test included). Intel was not run.
- The .deb's command-line tool reports `0.22.0+filmscan` and zaps the synthetic negatives.
- The downloaded packages match SHA256SUMS. The local build with a pretended `.17` is offered `0.22.0-filmscan`.

**Open: the update prompt on loose binaries**
- A binary outside the package managers' folders (a copy in `~/.local/bin`, an own build copied elsewhere) counts as
  self-updating to craft-update. It shows "Update and Restart" and an error that the release has no `.tar.gz` for the
  platform; nothing is installed.
- By craft-update's code, the published packages show "Download": the .deb lives under `/usr/lib`, the Windows build is
  unsigned, the macOS app's bundle id differs. Not tried with the installed packages.
- Never attach a platform `.tar.gz` to a release while this holds.

## 2026-11-29: local build 0.22.0+filmscan

**What**
- The app now looks for updates in this fork's releases and offers the download page; it installs nothing itself
  (`05be2e650`). Releases up to `.17` still ask upstream and so offer the official version.
- Merged upstream `v0.22.0` (`6d0e69a5f`). New after `4d838140`: the version, a profile fix for nightly builds and
  nightly CI and packaging. Only `Cargo.toml` and `Cargo.lock` conflicted (the version); the two rustls versions stay.
- Convert Negative is not in 0.22.0. #3985-#3987 and #3623 are open with unchanged heads; #4504 is mergeable.
- Installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing pushed.

**Testing**
- fmt, clippy, parity, layers, assets, roots, wasm, `gpu_matches_cpu` and Zap! on the London scans passed.
- Tests of the workspace and doctests: 6887 passed, 4 failed. One is the known version test. Two engine tests (smart
  previews) and one import thumbnail test passed in three further runs on their own.
- One test was left out: `running_out_of_device_memory_falls_back_without_stopping_the_gpu`. It holds GPU memory until
  none is left, which on an integrated GPU is the system's memory (about 71 of 94 GB here). Together with a VM and a
  second test run this had ended the desktop session. Don't run it beside other memory users.
- Update offer in the release build, against GitHub: `.10` (pretended) is offered `.17`, `0.22.0+filmscan` nothing.
- The Mac test's last change (the pretended version in `test-app.sh`) has not run on a Mac yet.

## 2026-11-28: v0.21.1-filmscan.17

**Published** from `fa4dbe02` (packages built from `1cbc797c`; only `README.md` differs): .deb, Windows and macOS
ZIPs, diff, patch series, SHA256SUMS and five new screenshots. The successor of `.10`.

**Contents:** upstream `main` up to `4d838140`; Zap! on thin scans with a fogged edge; straighten by the scene; flip
entries in the context menu. The notes warn that the catalog format goes from 13 to 14.

**Testing**
- The `.17` checks in the entry below.
- The maintainer tested the Windows build. macOS is not tested.
- The .deb's command-line tool reports `.17` and zaps all 25 scans of 202508BW.
- The downloaded packages match SHA256SUMS.

**Fork**
- `main` synced to upstream before the push (the pre-push hook checks only commits the fork lacks).
- `notify-services.yml` disabled on the fork, with the maintainer's OK; it did not run on publishing. Upstream's new
  nightly workflows stay enabled: none of them has a schedule.

## 2026-11-28: local build 0.21.1+filmscan.17 (not published)

**What**
- Merged upstream `main` at `4d838140` (CI green; `f5451ed3`), version `.17` (`373da748`). 143 commits (59 without
  merges) after `3249d213`: AI Defringe, Select by single rating, hiding all panels, Space opens a photo, the crop's
  size in pixels, import and face fixes, window, GPU and Flatpak fixes.
- 2 files conflicted, both sides kept: `to_json_for_merge` in `crates/develop/src/lib.rs` (our `negative`, upstream's
  AI Defringe fields) and a row of the parity checklist's history.
- Catalog format stays 14, `Cargo.lock` keeps the two rustls versions.
- Installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing pushed.

**Testing**
- `cargo xtask ci`: only the known version test failed (170 tests skipped their checks). parity, layers, assets, roots,
  wasm and `gpu_matches_cpu` passed.
- Zap! on the 355 truth crops, single and roll: byte-identical to `.16`.
- London DNGs, Zap! and a 900 px export: identical to `.14`.
- Headless screenshot of a zapped scan and the German panel.

**Upstream**
- Still v0.21.1. #3985-#3987, #3623 and #4504 unchanged; draft #4750 (UI on the Craft framework) still conflicting.

## 2026-11-28: local build 0.21.1+filmscan.16 (not published)

**What**
- Zap!… and the Film Scan panel have a new choice, as `develop.negativeZap {straighten: frame|scene}`: level the crop
  by the film's edge (the default, as before) or by the scene, as Auto Straighten reads it. The scene counts only when
  it is within 1 degree of the film's edge. A crop of the user's own is never turned. German strings added.
- On a thin scan the picture's long sides now sit 0.9 % inside the holes' inner edges instead of 1.5 %.
- Version `.16`, installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing pushed.

**Testing**
- 202508BW against the maintainer's crops: within 1 % 22 of 25 (18 in `.15`), all within 2 %. Angle, by the scene: a
  median 0.000 degrees off, 24 of 25 within 0.25 (by the film's edge: 0.28 and 10). The maintainer set those angles
  with Auto Straighten.
- The 330 older truth crops, single and roll, straightened by the edge: no crop better or worse than in `.15`.
- New engine test for the choice. `cargo xtask ci`: only the known version test failed; parity, layers, assets, roots,
  wasm and `gpu_matches_cpu` passed. Headless screenshot of the German dialog and panel.

## 2026-11-28: study, crops and angle on 202508BW (no code change)

**Crops** (the maintainer's, now in the truth file: 355 photos, set `bw0825`)
- `.15` against them: 18 of 25 within 1 %, all within 2 %. They are about 0.7 % wider at the top and 0.5 % at the
  bottom than Zap!'s, in the path that goes by the sprocket holes.

**Angle**
- Zap!'s angle (the holder's edge) is a median 0.28 degrees off on this roll. Auto Straighten, run after Zap!, gives
  the maintainer's angle on 22 of 25 within 0.02 degrees; they used that tool, so this roll alone proves little.
- The other 326 zapped truth photos: on the 50 whose angle the maintainer changed, Auto Straighten is closer than
  Zap! (median 0.24 against 0.42 degrees, within 0.25: 26 against 13). On the 276 where they kept Zap!'s angle, it
  differs by a median 0.24 degrees, by more than 1 degree on 23.

**Recommendation**
- Offer straightening by the scene as a choice in Zap!, falling back to the frame's angle where the two differ by more
  than 1 degree; keep the frame's angle as the default. Narrow the gap to the holes in the thin-film path.

## 2026-11-28: local build 0.21.1+filmscan.15 (not published)

**Problem**
- On the roll 202508BW (25 B&W 35 mm camera scans, copied without sidecars to `corpus/zap-202508BW/`), Zap! in `.14`
  found no frame on 14 scans and cropped the other 11 to the lower part of the picture.
- Cause: film counts as film above 8 % of the light through the holes. These scans are thin and fogged along one edge
  (a light leak): 0.03 to 0.12 on the fogged rebate, 0.17 to 0.56 on the other, a median of 0.05 to 0.10 in the
  picture, 0.0003 on the holder. So the denser film passed for holder.

**What**
- `c7a7ce9f`: where no frame, or only one row of holes, is found, `detect` looks again for film down to 2 % and takes
  that when it shows a larger strip with both rows. There the holes are read against their own light, the base is the
  thinner rebate of the two rows, the long sides go just inside the holes and light past the film's end is trimmed.
  New synthetic test. Version `.15` (`001788a2`), installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing pushed.

**Testing**
- 202508BW: a frame on 25 of 25, checked on contact sheets. No crop truth for this roll yet.
- 330 truth crops, single and roll: within 1/2/4 % unchanged. Only the GS1 135 sprocket folder changed (4 photos that
  were not zapped now are; 5 better and 1 worse by more than 0.5 %, the worse one in roll mode, beyond 4 % both times).
- London scans: the same output.
- As one roll, the 25 scans convert darker and richer than each on its own.
- `cargo xtask ci`: only the known version test failed; parity, layers, assets, roots, wasm and `gpu_matches_cpu`
  passed.

**Open**
- The maintainer's crops for 202508BW, then add them to the truth file.

## 2026-11-27: local build 0.21.1+filmscan.14 (not published)

**What**
- The maintainer tested `.13` and found it good: `filmscan` was fast-forwarded to `trial/upstream-20261126`.
- Merged upstream `main` at `3249d213` (CI green; `f57b8b4e`), version `.14` (`b62bde4d`). 169 commits (90 without
  merges) after `f778f0e0`: export subfolder variables, the HSL Color Mixer, one mask overlay rule, Upright fixes, a
  Settings filter, import of photos browsed in Local, window placement, looping smart albums, library paths that differ
  in letter case.
- 5 files conflicted, all kept both sides: a test in `tests_geometry.rs`, `de.json`, `de-formats.json`,
  `slider_named` in `widgets.rs` (upstream's spoken name, else our translation context for the negative sliders) and
  the parity summary (rewritten with `cargo xtask parity --write`).
- Catalog format stays 14. `Cargo.lock` keeps `rustls-rustcrypto 0.1.0-pre.0` and `rustls-webpki 0.103.16`.
- Built with `--features heif` and the pinned craft-fonts, installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing
  pushed.

**Testing**
- `cargo xtask ci`: fmt, clippy and heif passed; `test` failed only at the known version test. parity, layers, assets,
  roots, wasm and the 3 `gpu_matches_cpu` tests passed. 170 tests skipped their checks.
- Zap! on the 330 truth crops, single and roll: byte-identical to `.13`. `zap_on_real_scans` on the London scans: the
  same output.
- London DNGs, Zap! and a 900 px export, `.13` against `.14`: all 6 identical.
- Headless snapshot: Photo > Film Scan, the Film Scan panel and the two flip entries of the filmstrip's context menu
  are there.

**Upstream**
- Still v0.21.1. #3985 (`2404f941`), #3986 (`a529bdb2`), #3987 (`a9d3c229`) and #3623 (`b0797a9b`): heads unchanged,
  no ruling. @manueldeprada may push to the series' branches since 2026-11-25 and has not yet. Our #4504 is open.
- Draft #4750 ports the whole UI to the shared Craft framework. If it is merged, our panel, menu rows, Zap! dialog and
  tool strip button have to be rebuilt.
- New `.github/workflows/notify-services.yml` runs on release events, in the fork too, where its secret is missing.
  Disable it there before the next release (needs the maintainer's OK).

**Recommendation**
- No release now. Try `.14`, then publish it as the successor of `.10`.

## 2026-11-26: local build 0.21.1+filmscan.13 (not published)

**What**
- On `trial/upstream-20261126`: Flip Horizontal and Flip Vertical in the photo context menu (filmstrip, grid, loupe,
  compare), below the two rotate entries (`a5ae8df7`). Version `.13` (`3cbef880`).
- Built with `--features heif` and the pinned craft-fonts, installed as `~/.local/bin/lightcraft-cn`.

**Testing**
- `cargo xtask ci --quick`: fmt, clippy and heif passed; `test` failed only at the known version test. The steps
  after `test` were not run.
- Headless snapshot: a right-click on the filmstrip shows both entries; Flip Horizontal mirrors the photo. Flip
  Vertical was not clicked.

## 2026-11-26: trial build 0.21.1+filmscan.12 (not published)

**What**
- On `trial/upstream-20261126`: upstream `main` at `f778f0e0` (the newest commit with a green CI run at the time)
  merged (`a05f4193`), version `.12` (`49471700`; the merge's message names it too).
- 13 files conflicted. Decisions: the app id keeps `LIGHTCRAFT_APP_ID` and the flavor's id, with upstream's channel id
  for Nightly; presets use upstream's `blend_base`, which includes `to_json_for_merge`; `crop_dims` keeps
  `negative_zap::oriented_dims` (same result as upstream's new body); the captured import list and "Then Zap!…" are
  both kept; the Film Scan menu rows sit beside upstream's move of Capture Time and Tracklog to Photo > Metadata.
- Built with `--features heif` and the pinned craft-fonts, installed as `~/.local/bin/lightcraft-cn`. No .deb, nothing
  pushed.

**Testing**
- `cargo xtask ci`: fmt, clippy and heif passed; `test` failed only at the known version test (run just before the
  version bump). parity, layers, assets, roots, wasm and the 3 `gpu_matches_cpu` tests passed. 170 tests skipped
  their checks (corpus and models absent).
- Zap! on the 330 truth crops, single and roll: the same crops as `.11`. `zap_on_real_scans` on the London scans:
  the same output.
- London DNGs, Zap! and a 900 px export, `.11` against `.12`: not identical (mean difference below 0.9 levels, up to
  96 on single pixels, 2 to 20 % of pixels off by more than 2, mostly at edges). They look the same side by side.
- `lightcraft-cli render` of a DNG with a `.11` sidecar works (mean difference 0.9 levels).
- Photo > Film Scan has its three commands; the panel view matches `.11`.
- A copy of a 91,026-photo library opens: upgraded to catalog format 14, the old one kept beside it as
  `catalog.snap.v13-<seq>`.

## 2026-11-26: state after local build 0.21.1+filmscan.11 (no release)

**Upstream**
- Still v0.21.1 (2026-11-12). `main` moved fast on 2026-11-26: 730 commits (merges included) between `ddc0eef3`, the
  state merged for `.11`, and `02060784`. The craft-libs pin is unchanged (`b2d2a1e9`).
- Relevant for us: raw decoding keeps negative channels (#2278) and pushed shadows render differently (#2092); the
  menus have new `LAYOUT`/`SUBMENUS`/`HIDDEN` tables (#2194); catalog format 13 → 14. Nothing new in `crates/film`
  or the negative files.
- #3985 (`2404f941`), #3986 (`a529bdb2`), #3987 (`a9d3c229`): heads unchanged. On 2026-11-25 @smyrgeorge allowed
  @manueldeprada to push to the branches, so expect movement. #3985 conflicts with `main`.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`), `cr-4-panel` (`bc02c044`): unchanged,
  already in `filmscan`.
- #3623 (`b0797a9b`): open, conflicting, no ruling. Our #4504 (Pillow) is still open.

**Compared with `filmscan`**
- `filmscan` is at `f5924da7`; `.11` is not pushed. The published release is `.10`.
- Changed line ranges overlap in about 16 places in 13 files, plus `Cargo.lock`.

**Recommendation**
- No release. Do a trial merge now on its own branch, test it, and install it as a local build.

## 2026-11-24: local build 0.21.1+filmscan.11 (not published)

**What**
- Merged upstream `main` at `ddc0eef3` (`d022a152`) without conflicts; version `0.21.1+filmscan.11` (`f5924da7`).
  `Cargo.lock` keeps `rustls-rustcrypto 0.1.0-pre.0` and `rustls-webpki 0.103.16`.
- Built with `--features heif` and the pinned craft-fonts. No .deb, nothing pushed.

**Testing**
- `cargo xtask ci`: fmt, clippy and heif passed. `test` failed; a rerun of the workspace tests showed only the known
  version test. The corpus was mostly absent, so 160 tests skipped their checks.
- parity, layers, assets, roots and wasm passed one by one (wasm with warnings in `ui-egui`). The GPU equivalence
  tests (`gpu_matches_cpu` filter, 3 tests) passed.
- `zap_on_real_scans` found the frame on all 6 London scans. `LC_ZAP_DIR` must be an absolute path: with a relative
  one the test passes without looking at any scan.
- London DNGs, `develop.negativeZap` and a 900 px PNG export with the `.10` and `.11` CLI: all 6 byte-identical.
- Heal on a converted negative (one London scan): GPU and CPU exports differ by at most 1 level. A spot in plain sky
  looks seamless in `.10` and `.11`. A large spot across hard edges smears in both.

## 2026-11-24: state after v0.21.1-filmscan.10 (no release)

**Upstream**
- Still v0.21.1 (2026-11-12); `main` is at `ddc0eef3` and still says `0.21.1`. It has 31 commits (without merges)
  after `94219de0`, the state merged for `.10`: the pinned Heal (process V14, `spots::pinned`, `docs/heal-pinned.md`),
  Remove/Crop mode dropdowns (`labeled_dropdown`), balanced demosaic on the white-balanced mosaic (#1328, craft-libs
  `b2d2a1e94`) and app-drop teardown fixes. Nothing in `crates/film`, the negative or Zap! files.
- Only `crates/gpu/src/render.rs` changes (+8 lines): `spots()` reads the image back and runs the heal on the CPU for
  V14 photos with spots. Our `lin_needs_cpu_stage` routing sits elsewhere in the file and is not in upstream.
- #3985 (`2404f941`), #3986 (`a529bdb2`), #3987 (`a9d3c229`): unchanged, open, `CONFLICTING`, no comment or review
  since the last entry. #3623 (`b0797a9b`): unchanged, `CONFLICTING`, no ruling.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`), `cr-4-panel` (`bc02c044`): unchanged,
  already in `filmscan`.

**Compared with `filmscan`**
- `filmscan` is at `64b27887` and equals `fotofieber/filmscan`. The tag `v0.21.1-filmscan.10` is on an earlier
  commit (the build commit); only log entries came after it. Nothing unpublished apart from this log.
- A trial merge of `origin/main` (`git merge-tree`) is clean: no conflicts.
- Series layer, Zap!, roll mode and packaging: no overlap with the upstream changes.

**Risks**
- Process V14 changes how Heal and Remove spots render for new edits. Our negative step runs before spots, so the
  conversion is unaffected, but a negative with spots goes through the GPU readback; check one such frame.
- The demosaic change (#1328) alters raw renders slightly. Compare the London DNGs before and after, as on 2026-11-18,
  because Convert Negative amplifies small differences.
- The craft-libs pin moves again, so the build needs the network for the new rev.

**Recommendation**
- Wait. No new tag, the series is unchanged, and we have nothing new for users since `.10`.
- Merge `main` when upstream tags the next release (or when we need a fix from it). Expect no conflict now; check
  `Cargo.lock` for `rustls-rustcrypto 0.1.0-pre.0` afterwards.

## 2026-11-23: v0.21.1-filmscan.10

- Contents: `.9` plus upstream main `94219de0` (merged without conflicts) and one own change: while the Film Base or
  Gray eyedropper is armed the Develop view shows the whole scan (the crop tool's geometry), so the rebate outside
  the crop can be picked. Test: `the_selector_picks_outside_the_crop`; it fails without the change.
- Upstream, the PRs #3985-#3987 and #3623: unchanged since the entry below.
- Checks: `cargo xtask ci` green apart from the known version test; layers, assets, parity, roots and the GPU
  equivalence test pass. The Zap! check on real scans was not rerun (no Zap! code changed).
- Built: .deb locally; Windows and macOS on GitHub from `2e860474`. The maintainer tested the Windows build; macOS is untested.

## 2026-11-23: state after v0.21.1-filmscan.9 (no release)

**Upstream**
- Still v0.21.1 (2026-11-12); `main` is at `94219de0` and still says `0.21.1`. It has 36 commits (without merges) after
  `c17badc6`, the state merged for `.9`. They are #523 (Process V13: global Highlights and Shadows ease off at large
  amounts, Texture, grading wheel), craft-libs pins (`33be356`, then `2be967e`), SQLite/WAL record boundaries,
  extracting the #587 modules into craft-develop (#4656), and CI changes (nightly prereleases, then reverted in #4699).
  None touches `crates/film`, the negative or Zap! files, or `crates/gpu/src/render.rs`.
- #3985 (`2404f941`), #3986 (`a529bdb2`) and #3987 (`a9d3c229`) are unchanged since 2026-11-13: open, merge state
  unknown, no maintainer ruling. #3985's `updatedAt` moved on 2026-11-22 without a new comment.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`), `cr-4-panel` (`bc02c044`) are unchanged
  and already in `filmscan`.
- #3623 (`b0797a9b`) is unchanged since 2026-11-16 and now conflicts with `main`. No ruling.

**Compared with `filmscan`**
- `filmscan` is at `1867fe19` (UnZap!) and equals the tag `v0.21.1-filmscan.9` and `fotofieber/filmscan`: nothing
  unpublished.
- A trial merge of `origin/main` (`git merge-tree`) conflicts in one file, `crates/pipeline/src/local.rs`. Upstream
  moved about 1,300 lines of it into craft-develop. Our 24 added lines sit in the region that moved: the call
  `negative::apply_in` in `frame_airlight` and the test `the_airlight_proxy_of_a_negative_is_the_positive`.
  `frame_airlight` is still in `local.rs` upstream (line 260), so the resolution is to take upstream's file and
  re-add those two hunks. `Cargo.lock` and `Cargo.toml` merged by themselves, but upstream's lock still has
  `rustls-rustcrypto 0.0.2-alpha` and `rustls-webpki 0.102.8`: check for them after the merge.
- Also touched by the merge: the craft-libs pin moves from `52d2560c` to `2be967ec`, so the build needs the network
  for the new rev, and `crates/pipeline` now depends on craft-develop.

**Risks**
- The V13 process work changes how Highlights and Shadows render for new edits. The merge does not touch our
  negative step, but the London renders should be compared before and after, as on 2026-11-18.
- The airlight proxy of a negative depends on the moved code: the test above must pass after the merge.

**Recommendation**
- Wait. No new tag, the series is unchanged, and we have nothing new for users since `.9`.
- When upstream tags the next release, merge it then. Expect the one `local.rs` conflict described above.

## 2026-11-20: local build 0.21.1+filmscan.9 (not published)

**What**
- Merged upstream `main` at `c17badc6` (`8ea02895`): 100 commits after `27b755a9`. The one conflict was
  `assets/ATTRIBUTION.md`; we kept upstream's craft-fonts row (now with Noto Sans Hebrew in the web build) and left
  out the `docs/brand/` row, whose logos this fork removes. `Cargo.lock` merged by itself and keeps
  `rustls-rustcrypto 0.1.0-pre.0`. Upstream replaced `AGENTS.md` with the shared Craft rules.
- The Convert Negative series and the review fix branches are unchanged, so there was nothing else to take in.
- `crates/gpu/src/render.rs` `linear()` now asks `lin_needs_cpu_stage`, which still includes `negative::enabled`.
- Version `0.21.1+filmscan.9` (`e067e7ad`). Built with `--features heif` and the pinned craft-fonts.

**Testing**
- `cargo xtask ci`: fmt, clippy and heif passed. `test` failed only at the known version test. The steps after it
  (parity, layers, assets, roots, wasm) were run one by one and passed.
- `gpu_matches_cpu` passed. `zap_on_real_scans` found the frame on all 6 London scans (2–4 sides each). It was not
  compared with the `.8` results.
- `lightcraft-cli render` of a London DNG worked.

## 2026-11-20: state after v0.21.1-filmscan.8 (no release)

**Upstream**
- Still v0.21.1 (2026-11-12). The version in `main` is still `0.21.1`.
- `main` is at `c17badc6`: 100 commits (without merges) after `27b755a9`, the state we merged for `.8`. They are
  mostly keywording, craft-libs cut-overs (AVIF, codecs, raw), CR3/RAW fixtures and LR-BEHAV-LOCALIZE. None touches
  `crates/film`, the negative or Zap! files, or `crates/gpu/src/render.rs`.
- #3985 (`2404f941`), #3986 (`a529bdb2`) and #3987 (`a9d3c229`) are unchanged since 2026-11-13, with no review and
  no comment since 2026-11-18. GitHub shows their merge state as unknown.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`) and `cr-4-panel` (`bc02c044`) are
  unchanged and already in `filmscan` (`c0a0d408`).
- #3623 (`b0797a9b`) is unchanged since 2026-11-16: mergeable, no review.
- No maintainer has ruled on the series or on #3623. Upstream's rustls issue #2568 is still open.

**Compared with `filmscan`**
- Ours since `.8`: the split macOS build (`0ecc6068`), the publish.md update (`c6a92ab2`) and Pillow 13.0.0 for
  the dev-only Sony distortion check (`1d1f2eac`). None of them is user-facing.
- `1d1f2eac` changes `tools/`, which `publish.sh` does not leave out, so the `.8` packages no longer match HEAD.
  That only matters for a rebuild, and a new release needs one anyway.
- A trial merge of `origin/main` (`git merge-tree`) conflicts only in `assets/ATTRIBUTION.md`: our removal of the
  ArtCraft logos against upstream's new entries (#4312, #1915). `Cargo.lock` merges by itself and keeps our
  `rustls-rustcrypto 0.1.0-pre.0` / `rustls-webpki 0.103.16`.

**Risks**
- Upstream's `Cargo.lock` still has `rustls-rustcrypto 0.0.2-alpha`. If a later merge conflicts in `Cargo.lock`,
  the usual "take theirs, then `cargo update -w`" undoes `001f4778`. Afterwards check the lock for
  `rustls-webpki 0.102.8` and run `cargo update -p rustls-rustcrypto --precise 0.1.0-pre.0` again if needed.

**Recommendation**
- Wait. There is no new tag, the series is unchanged, and we have nothing new for users.
- Merge upstream `main` with the next release, or when upstream tags one.
- Dependabot: no open alerts on the fork. The 43 Pillow alerts were fixed by `1d1f2eac` (pushed 2026-11-18), and
  the 5 zip alerts were dismissed as "not used" on 2026-11-18, with the reason given in each dismissal.
- Also: the log moved from the end of `publish.md` into this file.

## 2026-11-18: macOS builds on two machines at once

- `0ecc6068`: `fotofieber-build.yml` compiles `aarch64-apple-darwin` and `x86_64-apple-darwin` in two parallel jobs
  (`build-macos.sh --target`), and a third job puts the universal app and the CLI ZIP together without compiling
  (`--prebuilt`, through `package.sh --skip-build`). It refuses binaries of another commit and an app that is not
  universal.
- `fetch-builds.sh` downloads only `filmscan-macos` and `filmscan-windows`. The intermediate `macos-bin-*` artifacts
  (kept 1 day) hold a `BUILT_FROM` that would overwrite the .deb's.
- Test run 44275374063 on `ci/macos-split`: macOS took 39 minutes instead of ~90 (aarch64 25 min, x86_64 36 min,
  assembly 3 min); Windows took 28. The app has arm64 and x86_64, the package README, the Film Scan library name
  and the CJK fonts, and is the same size as the `.8` release's to within 2 KB.

## 2026-11-18: v0.21.1-filmscan.8 published (upstream main + rustls fix)

**What**
- Base: upstream v0.21.1 + `main` at `27b755a9` (146 commits, untagged), see the merge entry below.
- Ours since `.7`: the rustls-rustcrypto bump (`001f4778`), package README (`62a29f90`), release notes that summarise
  upstream `main` in one line (`6a6315d2`).
- All four packages were built from `6a6315d2`: the .deb locally, Windows and macOS on GitHub (run 44254737667).
  macOS took ~90 minutes on the Intel runner (`.7`: 53); Windows ~28.
- Notes: a hand-written sentence for users under "What's new", and the `.6` screenshots reused.

**Testing**
- The user tried the Windows ZIP (the same file that was published, sha256 `d4352203…`): it works.
- The .deb's CLI renders the demo library. macOS is not tested by the maintainer, as the notes say.
- `publish.sh --check` passed. The published `SHA256SUMS.txt` matches the local one.

**Notes for next time**
- The release title from `publish.sh` still says "LightCraft v0.21.1 + Convert Negative". The notes say "+ main".
- The Windows test copy of the ZIP was removed after the release.

## 2026-11-18: merged upstream main, rustls-rustcrypto bump (no release)

**What**
- Merged `origin/main` at `27b755a9` (239 commits past v0.21.1, untagged). Conflicts: `Cargo.lock` (theirs, then
  `cargo update -w`) and `crates/engine/src/tests.rs` (kept `mod negative;` and upstream's `mod opened_folder;`).
- `001f4778`: `rustls-rustcrypto` 0.0.2-alpha → 0.1.0-pre.0 and `webpki-roots` 1.0.12. This drops `rustls-webpki
  0.102.8` and `crypto-bigint 0.5` (the 4 rustls-webpki Dependabot alerts; RUSTSEC-2026-0387, upstream #2568). It
  needs no code change. Taken from upstream's Dependabot PR #4381, whose gate fails on `harfrust` 0.16, not on this.
- Not taken: candle 0.11.1. It would clear the zip alerts, but upstream pins `=0.9.2` on purpose (later releases pull
  Oniguruma, a C library). zip doesn't reach us.
- `webpki-roots` is CDLA-Permissive-2.0, which is not in the house allowlist. That's unchanged since 1.0.10;
  it's upstream's to decide.
- Version `0.21.1+filmscan.8`.

**Testing**
- `cargo xtask ci`: everything passed except the known version test. The steps after `test` (GPU, parity, layers,
  assets, roots, wasm) were run one by one and passed.
- `gpu_matches_cpu` passed.
- `cargo test -p lightcraft-fetch`: 29 tests passed.
- `zap_on_real_scans` on `negatives-london`: the frames and Zap! measurements are identical to before. The converted
  pictures differ (up to 55 levels on 170429, ~3 levels darker on average).
  - The cause is upstream: plain renders of the same DNGs differ the same way between upstream v0.21.1 and `main`.
    Ours are byte-identical to upstream's in both states.
  - Probably the TIFF/DNG decode moving to craft-libs (#4244 and following).

**Next**
- Release when upstream tags; the release notes then need the upstream commits summarised. Nothing is pushed yet.

## 2026-11-18: README changes no longer force a rebuild

- Until `.7`, every package contained the repository's `README.md`, and `publish.sh` refused packages whose source
  differed from HEAD outside `packaging/fotofieber`. So the README note that Windows was tested (`419ec87e`), written
  after the builds, meant building all three platforms again (macOS about 50 minutes).
- Now the packages carry `packaging/fotofieber/README-package.md` as their README (`build-deb.sh`,
  `build-windows.ps1`, `build-macos.sh`), and `publish.sh` leaves `README.md` out of its check (`same_source`).
- `README.md` no longer names versions or test results. Those are in each release's notes.
- New: `publish.sh <tag> --check`, and the "Docs only (no release)" section above.
- The new package README reaches users with the next build. The Windows and macOS scripts were not run here: the
  next `fetch-builds.sh` run tests them.

## 2026-11-18: state after v0.21.1-filmscan.7 (no release)

**Upstream**
- Still v0.21.1 (2026-11-12). `main` has 239 commits since then (last 2026-11-17), none on Convert Negative,
  `crates/film` or the negative files. They are mostly the craft-libs cut-over (codecs, gain map, print, PSD, MRW).
- #3985 (`2404f941`, mergeable), #3986 (`a529bdb2`) and #3987 (`a9d3c229`) are unchanged since 2026-11-13. #3986
  and #3987 are conflicting. No review, comment or label since then.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`) and `cr-4-panel` (`bc02c044`) are
  unchanged and already in `filmscan`.
- #3623 moved to `b0797a9b`, but only by merging `main` (0 own commits since `45b866f8`): no new ideas. No review.
- No maintainer has ruled on the series or on #3623.

**Compared with `filmscan`**
- `filmscan` has nothing since `419ec87e` apart from the `.7` log entry.
- A trial merge of `origin/main` (`git merge-tree`) conflicts only in `Cargo.lock` and `crates/engine/src/tests.rs`.
  16 files are touched by both sides; the next upstream tag should merge cleanly apart from those two.

**Recommendation**
- Wait. There is nothing to take in and nothing new of ours to ship.
- Release next when upstream tags a release after v0.21.1 (as `v<x>-filmscan`), when the series changes, or when we
  have new work of our own.

## 2026-11-16: v0.21.1-filmscan.7 published (first Windows and macOS builds)

**Upstream**
- Not checked again for this release. It was a packaging release on the same upstream v0.21.1 as `.6`, built the
  same day.

**New compared with v0.21.1-filmscan.6** (10 commits, all ours):
- Zap! speed: the sample grid is measured in parallel (`5d51127a`), and a frame's crop is cut out once
  (`9eb444c4`).
- Windows x64 and macOS universal builds on GitHub (`4eeb1226`): `.github/workflows/fotofieber-build.yml` and
  `fetch-builds.sh`. `LIGHTCRAFT_FILMSCAN=1` gives them their own settings folder, library and app id
  (`crates/engine/src/flavor.rs`).
- The programs are named like the Linux commands: `lightcraft-filmscan.exe`, `lightcraft-filmscan-cli.exe` and,
  on macOS, `lightcraft-filmscan-cli` (`422e0741`, `e1751ec9`). The macOS app is `LightCraft Film Scan.app`.
- README and release notes: Windows and macOS downloads with install steps, and "use at your own risk"
  (`4d203ee3`, `aabe7e56`, `419ec87e`).
- The macOS job runs on `macos-15-intel` (`e66969a9`).
- Version `0.21.1+filmscan.7` (`de6a89c2`). All packages are built from `419ec87e`.

**Testing**
- `cargo xtask ci --quick` passed, apart from the known version test.
- The user tried the Windows build: it works well.
- Nobody has started the macOS app. On GitHub, only the command-line tool was started, on an Intel Mac. The README
  and the notes say the macOS build is not tested by the maintainer.

**What went wrong on the way**
- The first push of the workflow file was refused: the gh token lacked the `workflow` scope. Fixed with
  `gh auth refresh -h github.com -s workflow`.
- `macos-15` (Apple silicon) got no runner twice: the job was cancelled after 15 minutes with "not acquired by
  Runner". `macos-15-intel` got one at once. Its build takes about 50 minutes, against about 20 for Windows.
- The ZIPs contain `README.md`. A README change after a build means building again: `publish.sh` refuses
  packages whose source differs outside `packaging/fotofieber` and the workflow file.

## 2026-11-16: state before v0.21.1-filmscan.6

**Upstream**
- Still v0.21.1 (2026-11-12). `main` has 133 commits since then, none on Convert Negative or `crates/film`. They are mostly the craft-libs cut-over (TIFF/JPEG/PSD/print).
- #3985 (`2404f941`, mergeable), #3986 (`a529bdb2`) and #3987 (`a9d3c229`) are unchanged since 2026-11-13. #3986 and #3987 are conflicting. There is no review and no comment since then.
- @manueldeprada's `cr-2-pipeline` (`f84a8499`), `cr-3-engine` (`4c800191`) and `cr-4-panel` (`bc02c044`) are unchanged. We took them in with `c0a0d408`, and @smyrgeorge hasn't yet.
- #3623 (`45b866f8`) is open and mergeable, with no review. It only merged `main` (2026-11-13 to 15): no new ideas.
- No maintainer has ruled on the series or on #3623.

**New compared with the published v0.21.1-filmscan.2** (12 commits, all ours or already taken in):
- @manueldeprada's fixes to the series (`c0a0d408`), and Zap! measuring a turned frame straightened.
- Zap! is only Photo ▸ Film Scan ▸ Zap!… (`3920d313`).
- B&W Negative, and "Then Zap!…" in the import review (`b7cda261`).
- The rebate is found where the film fills the scan (`e2c6bf8d`).
- As One Roll, the frames agree on their crop (`6071bd2d`).
- Speed (`31617013`, `58de1617`, `b6898ae2`):
  - Zap! on a selection works on up to 4 photos at once: 24 scans of 61 MP take 17.6 s instead of 9.0 s.
  - A final render of a negative is ~0.6 s faster.
  - Results are byte-identical on the 330-scan eval, single and roll.

**Risks**
- The parallel Zap! is new. Its tests pass and the eval is identical, but nobody has used it in the app yet: check the activity row, Cancel and the single undo step.
- `b6898ae2` changes upstream code (the colour noise model). That is a possible merge conflict later, and a candidate PR upstream.
- The series is still unreviewed upstream, so its hashes may change again.

**Recommendation**
- Release now as `v0.21.1-filmscan.6`. Nothing upstream is waiting to be taken in.
- The .3–.5 builds were never published but were installed locally, so the number goes past them.
- Credit @manueldeprada in the notes for the `cr-*` fixes.

## 2026-11-14: could AI improve Zap!'s crop? (study, no code change)

**Method**
- The 330 truth crops were checked against Zap! filmscan.5 (single mode: 106/141/171 within 1/2/4 %), with overlays of the worst rolls.
- A temporary candidate dump gave an oracle: the best of Zap!'s own edge candidates per side.

**The 159 misses over 4 %**

| Count | Cause | Zap! error? |
|---|---|---|
| ~85 | The user kept the sprocket holes or the film edge (Sommer every frame, PhoenixII and Kentmere partly) | No: a margin choice |
| ~22 | Composition crops inside the frame | No |
| ~23 | Slides | |
| ~9 | Zuerichsee: the user turned the photo, so its truth is in other coordinates | No |
| ~25–30 | A scene edge taken for the frame (dark sky or night, RPX/Kentmere, GS1), or the film fills the scan | Yes |

**Oracle**
- Picking the best existing candidate per side gives 114/149/181, only +8/+8/+10 over Zap!.
- So a learned scorer over the existing candidates (the cheap route) can gain at most ~3 % of photos.

**Existing models**
- SAM 3 is in-tree, but it is gated, 3.4 GB, under a licence outside the allowlist, and runs on the CPU on Linux. It segments objects, not a camera gate against a dark scene.
- Generic edge detectors find the edges Zap! already has.
- None addresses the real failure.

**Own CNN**
- The real errors are ~30 photos, too few to train or to validate an edge model.
- It would need several hundred checked frame crops (frame crops, not composition crops) from varied rolls.

**Recommendation**
- No AI for now.
- The bigger lever is the margin: let Zap! keep the holes when the user wants it (per roll, remembered), and keep the truth clean (a flag for composition crops).
- Revisit a small CNN once ≥ 300 checked frame crops exist.
## 2026-11-14: scheduled workflows off on the fork

- FreeBSD, Release and Windows ARM64 are disabled on `FotoFieber/lightcraft-filmscan` with `gh workflow disable`.
- They ran upstream's nightly checks on `filmscan` every day and failed only because of the `+filmscan` version: the xtask version test, and Release's "Resolve version" in its dry run.
- Releases of this fork are built with `build-deb.sh`.
- `gh workflow enable <name> -R FotoFieber/lightcraft-filmscan` turns one back on.

## 2026-11-14: local build 0.21.1+filmscan.5 (not published)

- `e2c6bf8d`: Zap! finds the rebate on a scan the film fills. The base comes from between the sprocket holes, else from an even, narrow edge strip.
- `6071bd2d`: Zap! "As One Roll" makes the frames agree on their crop. A frame keeps its own edge where the roll's would reach onto blank film. It also fixes a pooled-measurement error on mixed selections.
- Scored against the user's crops with `corpus/zap-1114/tools/` (`truth.py`, `score_eval.py`, ignored test `zap_eval_on_truth`).
- Results, within 1/2/4 %:
  - B&W roll: 6/9/30 → 19/25/34 (19/26/35 as one roll).
  - Holdout: 79/101/117 → unchanged, 83/107/125 as one roll.
  - Tune: unchanged.
- `ci --quick`: the expected version test fails. `layers`, `assets`, `roots` and `parity` pass.

## 2026-11-14: local build 0.21.1+filmscan.4 (not published)

- `3920d313`: Zap! is only Photo ▸ Film Scan ▸ Zap!… (the command keeps no menu of its own).
- `b7cda261`, two changes:
  - Zap!'s Film choice gains B&W Negative. It uses the Monochrome profile, and the base still comes from the rebate, so XP2's coloured base turns black.
  - The import review has "Then Zap!…" in every mode.
- Tests:
  - `ci --quick`: the expected version test fails.
  - `find_similar::stopping_leaves_the_view_alone…` failed under full load and passed on its own. It is known to be flaky.
  - `layers`, `assets`, `roots` and `parity` pass.

## 2026-11-14: local build 0.21.1+filmscan.3 (not published)

- `c0a0d408` takes in @manueldeprada's `cr-2-pipeline`, `cr-3-engine` and `cr-4-panel` fixes against `a9d3c229`.
  - The two conflicts in `crates/engine/src/cmd/negative.rs` were resolved: we kept the "Film Scan" undo label and their section-enable change.
  - One clippy fix in their test: `field_reassign_with_default` under Rust 1.99.
- Zap! now measures a turned frame straightened. Measure Again and Zap! share `negative_zap::measure_in`, so they read the same pixels.
  - The test `zap_measures_a_turned_frame_as_measure_again_does` fails without this change: the old Zap! read the rebate as the picture's black.
- Tests:
  - `cargo xtask ci --quick`: only the expected version test fails.
  - `layers`, `assets`, `roots` and `parity` pass.
  - `gpu_matches_cpu` passes.
  - Zap! on the London scans runs without errors.
- Wait for the user's test before publishing. When the PR author takes the fixes in, check whether their hashes changed and credit @manueldeprada.

## 2026-11-14: state after v0.21.1-filmscan.2

**Upstream**

- The latest release is v0.21.1 (2026-11-12). `main` has 44 commits since then, none on Convert Negative, and the version is still 0.21.1.
- Only part 1/4 (#2490, `crates/film`) is merged.
- #3985, #3986 and #3987 (by @smyrgeorge) are open. They have no maintainer review, and GitHub shows their merge state as unknown.
  - Their heads have not moved since the review round we took in: `2404f941`, `a529bdb2` and `a9d3c229`.
  - The activity on 2026-11-13 was CodeRabbit and @manueldeprada.
- New since our release: @manueldeprada fixed the valid CodeRabbit findings on stacked branches in his fork. He asked @smyrgeorge to take them in, which hasn't happened yet.
  - `cr-2-pipeline` `f84a8499`:
    - preset scaling starts from the merged settings;
    - a missing `balance` means 1;
    - the blank canvas of a warp is left alone.
  - `cr-3-engine` `f80c0dc6` and `4c800191`: the picker clamps each pixel before averaging, and keeps the image-size radius.
  - `cr-4-panel` `5216dce2`, `0d3be5fd` and `bc02c044`:
    - switching on or picking turns the section back on;
    - picks map to the unwarped scan;
    - a picked gray stays gray;
    - the measurement follows a straightened crop;
    - the menu shows a hidden conversion.
  - The whole delta: 13 files, +225 −28, on the same merge-base as the PR heads (`a75497d6`).
- #3623 (@mcalapurge) is open and mergeable. It merges `main` every day and has no review.

**Compared with `filmscan` (`54406b49`)**

- We hold v0.21.1 and the series exactly at the PR heads above. Upstream has nothing on Convert Negative that we lack, apart from @manueldeprada's fix branches.
- The fix delta applies cleanly to all files except `crates/engine/src/cmd/negative.rs`. That file has two conflicts with our Zap! refactor:
  - our `measure_scan` calls `measure_in`, which Zap! shares;
  - their change adds a straightened-crop branch to it.
  - Both are small. Keep their branch inside `measure_scan`, and keep `measure_in` for Zap!.
- Check the behaviour too:
  - Zap! straightens and then measures through `negative_zap::measure_in` on the crop's box. After the fix, a manual Measure Again on a turned crop samples the straightened crop, but Zap! still measures the unstraightened box.
  - Decide whether Zap! should use the same path: `frame_for` + `sample`.
- About 5,950 lines differ from v0.21.1. About 2,200 of them are Zap! alone, which exists only here.

**Recommendation**

1. **Don't publish today just for these fixes.** They are correctness fixes on top of the PRs, not yet accepted by the PR author. Their hashes may change again when @smyrgeorge rebases.
2. **Watch #3985–#3987.** Once @smyrgeorge takes in the `cr-*` fixes, or a maintainer reviews the PRs, take in the delta against `a9d3c229`, as described above, and release it as `v0.21.1-filmscan.3`.
3. **Do the next upstream release first.** If upstream tags v0.21.2 or v0.22.0 before step 2, merge the tag first. If the fixes are still only on @manueldeprada's branches by then, take them in together and credit him. That gives one release instead of two.
4. **Keep Zap! here for now.** Offer it upstream (as a 5/4 PR or an issue) only after 2–4 are merged. Before that it would stack on unmerged work and add review load. Whether to offer it at all is the user's decision.
5. When taking in the fixes, also align Zap!'s measurement on turned crops with the new straightened path, and measure it on the Zap! evaluation set before releasing.
