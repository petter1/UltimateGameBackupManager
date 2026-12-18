# Notes for Claude

Read by every Claude Code session in this repository. The maintainer writes in German; answer in
German and address them informally ("du"), keep code, commits and docs in English.

## Before starting any work

Several sessions work on this repository, often on the same day. Before writing code, look at
what already exists, so no work is done twice:

1. Read "Current state" below and the roadmap item the work belongs to.
2. `git fetch origin` and list the remote branches (`git branch -r`) and the open pull requests
   (GitHub tools). A branch or pull request for the same roadmap item means: continue there,
   don't start anew.
3. Read the code the change touches before planning it.

## What cloud sessions can't do

- **Delete remote branches or force-push**: the cloud environment (claude.ai/code) refuses
  `git push --delete` and `git push --force-with-lease` as destructive. So: never push something
  that would need to be undone that way, and use a new commit instead of amending a pushed one.
  A branch that has to go is deleted by the maintainer on GitHub. A Claude Desktop session on the
  Mac can't do it on its own either: its auto mode refused `git push --delete` (2026-11-09).
- **`git push` to any branch but the session's own**: the git proxy refused it on 2026-11-12
  ("Internal Server Error"); on 2026-12-16 a push to another pull request's branch
  (`claude/m2-unrar-helper`, with the maintainer's OK in the chat) went through. Push only with
  that OK, and expect a refusal. The GitHub API's write paths for files and merges
  (`contents`, `merges`) are refused by the proxy (2026-12-16), but a pull request's "Update
  branch" works: `gh api -X PUT repos/petter1/UltimateGameBackupManager/pulls/<n>/update-branch`
  merges its base into it on GitHub (used for the handover merges of `main` that day; for a
  stacked pull request, update the lower one first).

## Before a session ends

Before a session is archived (or the work is handed over), two things hold, so every session and
every branch starts from the latest state:

1. **`CLAUDE.md` on `main` is up to date**: "Current state" below describes what this session
   changed, merged in its own small `docs/` pull request.
2. **Every open branch has the new `main`** (and with it this file): `git fetch origin`, then for
   each branch of an open pull request `git merge origin/main`, resolve conflicts, run the checks
   (see "Where things are") and push. Cloud sessions merge instead of rebasing, because a rebase
   needs a force-push, which they can't do (see above); with squash merging both give the same
   commit on `main`. A session that can force-push (on the Mac) may rebase its own branches.

## Current state

Handover between sessions; the session that changes the state updates this section. New sessions
start from `main` and only see what is there, so the update goes to `main` in its own small
`docs/` pull request (merged right away), not only in the feature branch. As of 2026-12-18:

- **Open pull requests and what they are based on** (2026-12-18; update it with the bullets
  below). A pull request on another one's branch is retargeted to `main` once that one is merged:

  ```mermaid
  flowchart RL
    main(["main"])
    p11["#11 M1 · 3DS install"] --> main
    p49["#49 M1 · Link by QR code"] --> p11
    p13["#13 M1a · resume tasks"] --> main
    p22["#22 M1a+ · notifications"] --> main
    p83["#83 M2 · disc covers"] --> main
    p88["#88 M2 · title screens, logos"] --> p83
    p91["#91 M2 · discs in archives"] --> p88
    p74["#74 M2 · RAR/7z helper"] --> main
  ```

- **Diagrams** (2026-12-16, documentation only): Mermaid diagrams, which GitHub draws, in the
  roadmap (how the app is meant to work, the milestone map with each one's status, task states
  and queues, naming of library items, database updates, M5c, M1b, M6a, M9, M10), the Link
  protocol (a session, commands and fallback), the Git workflow and the README. The milestone
  map's colours say what is done: update them when a milestone moves. Labels in English like
  the rest of the docs; a diagram that only works with `<` or `>` in a label breaks, so leave
  those out.

- **This repository is public**: its Actions runs cost no minutes, macOS included (the 10× for
  macOS counts only in the maintainer's private repositories, which use up the account's
  minutes). Keep macOS in CI and in the release build (the maintainer, 2026-12-17).
- **CI runs again since 2026-11-30** (the Actions minutes were gone 2026-11-13 to 11-30). The
  macOS job often finds no runner: it ends "cancelled" with no step run ("The job was not
  acquired by Runner … capacity constraints"). That isn't a failure of the code: rerun it with
  `gh run rerun <run id> --failed --repo petter1/UltimateGameBackupManager` (cloud sessions:
  `gh api -X POST repos/petter1/UltimateGameBackupManager/actions/runs/<run id>/rerun-failed-jobs`),
  as often as needed (needed for #66, #67 and #69 on 2026-11-30; on the night of 2026-12-17/18
  five tries over six hours before a runner came). Documentation-only pull requests may still be
  merged without CI (`--admin`); code waits for CI.
- **CI runs again** (2026-11-10 morning, all three systems; the macOS runners were missing on
  2026-11-09 evening). Merged 2026-11-10: #45 and #47 (documentation, the comparison with
  vcinject in the roadmap), #46 (both discs of a two-disc GameCube game hashed), #36 (a game
  already queued isn't queued again; tried on the Mac), #41 (M1c "Copy all to drive"; tried on
  the Mac on disk images, item 5 in "Waiting for the Mac" for WiiGames with real discs).
- **Merged 2026-10-31 after review**: #20, #24, #7 (the long sleep test is still due), #35, #38,
  #40.
- **M2, game databases: first part merged 2026-11-13** after a scan of the real collection on
  the maintainer's Linux computer (gamestation is HFS+, mounted read-only there; the maintainer
  agreed that this counts in place of the Mac; test log entries of 2026-11-12/13): #48 (No-Intro
  lists of GB, GBC, GBA, NES, SNES, Mega Drive in `assets/databases/no-intro/`, `src/romdb.rs`
  identifies by SHA-1, CRC32, serial; checksums per file in `library-checksums.json`), #53 (the
  app refreshes the lists once a day by ETag, `src/romdb/update.rs`), #56 (Redump lists of Wii
  and GameCube in `assets/databases/redump/`, discs named by game ID; fixed before merging: no
  Redump name when GameTDB names the whole game ID differently, since hacks keep another game's
  code), #59 (a zip named like a ROM is read as the ROM in it), #58 (discs without a Redump name
  take GameTDB's name from `twbm_idmap`; items that are only a title ID take a folder's name
  above them), #62 (RAR and 7z through an external 7-Zip, `src/library/sevenzip.rs`: a RAR/7z
  with one ROM is that ROM; a bare title ID takes the name from a `meta.xml` in a Loadiine
  archive nearby; what an archive holds is kept in `library-archives.json`), #64 (Wii U titles
  named by product code, `WUP-P-AF6P`, take GameTDB's name from
  `assets/databases/gametdb/wiiu.txt`, with `(v400)`/`(DLC)` kept; vWii titles the Redump name
  of their Wii/GameCube game). The name shown:
  Redump, then GameTDB, then the disc's or file's. On the real collection 1 bare title ID is
  left (an NUS inject: encrypted, no readable name), of 110 product codes 1 (`WUP-P-HITS`, not
  in GameTDB). **Merged 2026-11-30**, tested on the maintainer's Linux computer
  with gamestation instead of the Mac (the maintainer asked for it; test log 2026-11-30): #66 (a
  known ROM links to its release in libretro-database's DAT on GitHub, at its line, which the
  daily check notes in `databases/<source>/<list>-lines.tsv`) and #67 (the daily check refreshes
  GameTDB's Wii U list, kept only when its titles changed). **Tested the same way, merged once CI
  is green** (the macOS runner was missing; items 9 and 10 in "Waiting for the Mac" are ticked
  off): #69 (`claude/m2-artwork`: box art of identified ROMs from libretro's thumbnails,
  `src/library/artwork.rs`, kept as JPEG in `covers/libretro/`), then #71
  (`claude/m2-library-cards`, retarget to `main` after #69: the library looks like the drive's
  list of games – one component for both, `src/ui/components/game_list.rs`, cards or a table by
  the drive's `view_as`; an info window, `src/ui/modals/library_info.rs`; sizes with one
  decimal, `src/util/size.rs`; the flat box art turned into a box seen at an angle,
  `src/library/box3d.rs`). **#71 merged 2026-12-17; the draft #83** (`claude/m2-library-disc-covers`,
  on `main` since then): Wii and GameCube discs in the library show the drive's GameTDB
  covers through the drive's own code and file (`covers.rs`: `cover_path`, `cover_urls`;
  `covers/<game ID>.png`), a library item's picture is an `Art` (release or disc); and an outage
  of libretro's thumbnail server (every folder 404 on 2026-11-30) no longer notes all box art as
  missing for a month. Seen loading on the real collection (120 of 124 game IDs); a draft until
  the maintainer has looked at it in the window (filter Wii and GameCube in the library), then
  a test log entry and merge.
  **From `main`, independent of that stack**: the draft #74 (`claude/m2-unrar-helper`: RAR and
  7z without 7-Zip, taken over from ps5upload – `crates/ugbm-unrar` is its own program with
  UnRAR, `src/library/rar.rs` the app's end, 7z with `sevenz-rust2`, `third_party/` ps5upload's
  patched crates, `LICENSES/UnRAR-exception.md`; the repository becomes a workspace, so the
  checks get `--workspace`; same result as 7-Zip on the real collection; the release packaging
  with the helper isn't built yet). Next for M2: more artwork (title screens and logos; discs inside RAR/7z, whose game ID
  isn't read), the build refreshing the
  snapshot, the other platforms, `unar`/`lsar` when 7-Zip is missing. 3DS needs no GameTDB yet: CIAs have SMDH names, and cartridge
  dumps (`.3ds`) aren't read and aren't in the collection.
- **M1, install on the 3DS**: pull request **#11** (`claude/m1-3ds-install-and-consoles`), open,
  waiting for the Mac (item 6 in "Waiting for the Mac" on its branch): install a CIA as a task
  (no Pause: vcinject Link waits without a timeout), start and delete titles, "Update" vcinject
  Link to the 13 the app ships (`assets/vcinject-link.cia`), consoles found every 15 seconds,
  titles in `consoles.json`. **On top of it: #49** (`claude/m1-link-qr-install`, base #11's
  branch): the first install of vcinject Link by QR code for FBI ("Install vcinject Link" in My
  Consoles, a QR button next to every CIA), served by `src/link/serve.rs` while the window is
  open; item 7 in "Waiting for the Mac". CI green on both. Merge #11 first, then retarget #49 to
  `main` (it is a draft; mark it ready after the test on the 3DS).
- **M1a, unfinished tasks after a restart**: pull request **#13** (`claude/m1a-resume-tasks`),
  open; try again on the Mac after the review's changes. #11 and #13 both touch `jobs.rs` and
  both call their "Waiting for the Mac" item 6: the one merged second adds `SavedJob::Install`
  (`to_saved`, `leftovers`, `restore`; `UpdateLink`/`Title` are better dropped than resumed) and
  renumbers its item.
- **M1a+, notifications**: pull request **#22** (`claude/m1a-plus-system-notifications`), open,
  reviewed; the banner hasn't been seen on the Mac (likely reasons: notify-rust on macOS sends
  when the handle is dropped and ignores errors; mac-notification-sys falls back to
  `com.apple.Terminal` for an unregistered bundle id; the old `NSUserNotificationCenter` API).
- **vcinject Link 14 – waits for the maintainer's decision**, not started: a receive timeout and
  the main loop during installs (Pause would work again), the stream install command 19 (CIAs
  over 4 GiB), answering `ugbm?`, `commands` in info. Needs devkitPro (not in cloud containers)
  and the decision where Link is developed from now on ("Open questions" in the roadmap).
- **Next on the Mac, in this order**: #13, #22, #11 and then #49 (3DS), #41 on WiiGames with
  real discs (optional), the long sleep test for #7, item 3 of "Waiting for the Mac", and #74's
  macOS release package (item 11 on its branch). On the Linux computer: #83 (filter Wii and
  GameCube in the library), then #88 (GBA, "Info"), then #91 (a scan: Wii and GameCube
  archives with a game ID, name and cover). Each one
  that works is merged by Claude after a quick review, without asking (see "Merging" below).
  Every open pull request's branch has `main` of 2026-12-18 (with #90) merged in, by "Update
  branch" on GitHub, the stacked ones after the one below (#49 after #11, #88 after #83, #91
  after #88); CI green on all eight.
- **M2b** (#26): "Hash mismatch" explains a missing update partition (#38), both discs hashed
  (#46); nod's H0–H3 validation fails on WBFS as it is (see the roadmap).
- **Trying the app in its window on the Mac**: a debug build copied under a name with
  "portable" (e.g. `UGBM-portable`) uses `UltimateGameBackupManager-data` next to it, so a
  `config.json` there with a disk image as `mount_point` and a folder of fake discs as the only
  ROM source leaves the real library alone. Clicks and screenshots from a small Swift tool
  (`CGEvent`, `CGWindowListCopyWindowInfo`, `screencapture -l`); iced has no accessibility tree.
  The same works on the maintainer's Linux computer (Arch, Rust installed): with the drives
  plugged in there (`/run/media/<user>/gamestation`, `…/WIIGAMES`), a portable build's
  `library.json` and `library-checksums.json` show what the scan found, without clicking;
  `unshare -rn` starts it without a network. Long builds and the app run there in a named tmux
  session (`tmux-monitor-archive run <name> -- '<command>'`), so the maintainer watches them in
  tmux Monitor. Other Claude sessions work on that computer too: test other branches in a
  `git worktree`, never switch the main checkout's branch under another session, and don't write
  to `~/Games` (the maintainer's games for Dolphin and ES-DE, kept by another session).
- **Nintendo first** (2026-11-14, the maintainer): there is no PS5 to test with, so M10 (the PS5,
  planned in the roadmap) waits; from ps5upload only what the Nintendo side needs is taken for
  now.
- **ps5upload** (2026-11-14, the maintainer): no fork of it. Instead (1) the PS5 becomes one more
  device here, talking AVA1 (ps5upload's protocol, `phantomptr/ava1`) to ps5upload's payload;
  (2) its ideas are taken over ("From ps5upload" in the roadmap: after the RAR helper, #74, next
  resumable copies with verification); (3) the core is built without iced (M9), so the UI can
  change later. Check ps5upload's code first and take over as much as possible, invent only
  where needed, and credit every reuse (file header with ps5upload's copyright and the commit,
  the README's credits, the changelog). A reference clone is on the maintainer's Linux computer
  at `~/Repositories/ps5upload` (`git pull --recurse-submodules` updates it); cloud sessions
  read it on GitHub.
- **ES-DE and macOS leftovers in the roadmap** (2026-11-30, the maintainer, documentation only,
  nothing built): #78 – the scan shows macOS leftovers (`._*` only with the AppleDouble magic
  `00 05 16 07`, `.DS_Store`, `.Spotlight-V100` …), "Clean up" removes them on every system, and
  copying never takes them along (M5b, M1c). #79, #80, #81 – the new milestone **M5c, ES-DE as a
  target** after M5b: ES-DE's ROM folders laid out and kept, its gamelists and media cleaned up
  (`<alternativeEmulator>` kept), scraped data shared both ways (the scraper stays in ES-DE),
  games in their own folder fixed with `<folderlink>`/`<nomultiscrape>` (ES-DE's scraper
  misnames `Title [ID]/game.iso` by file name; found and fixed by hand on the maintainer's Linux
  computer). The same day a session merged the Wii/GameCube discs of gamestation into
  `~/Games` there with scripts (not with the app); its log is `~/Games/ugbm-auftrag.md`.
- **#74 on 2026-12-16**: its Windows job had failed since 2026-11-30 at least (`extern` block in
  `crates/ugbm-unrar/src/main.rs` without the `unsafe` Rust 2024 wants; only compiled on
  Windows), fixed; and ps5upload's message when Windows blocks the unsigned helper (Smart App
  Control, its 12.6.23) taken over into `src/library/rar.rs`. The files taken over were checked
  against ps5upload's 79a4740d: `unrar` and `ps5upload-unrar` unchanged, `sevenz-rust2` only got
  an addition this app doesn't use (`third_party/README.md`). Also fixed there: a zip under a
  ROM's name (`game.gba`) was read only through 7-Zip (`read_rom` knew zips by extension; the
  same on `main` since #59), so `a_zipped_rom_is_read_like_an_unpacked_one` fails without 7-Zip
  on every branch but #74 (CI's runners have 7-Zip; in a cloud container `apt-get install 7zip`).
- **#74's release build, 2026-12-17**: the packaging (helper next to the app, `LICENSES` beside
  it) had never run; the Release workflow started by hand on the branch (`gh api -X POST
  repos/petter1/UltimateGameBackupManager/actions/workflows/release.yml/dispatches -f
  ref=<branch>`; builds everything, publishes nothing without a tag) found four problems, fixed
  in `.cargo/dist.toml`, the Justfile and the release notes: libstdc++ instead of libc++ on Linux,
  `/EHsc` and `-maes -mssse3` for clang-cl, no helper for 32-bit Windows (unrar_sys declares
  UnRAR's `__stdcall` functions `extern "C"`) nor i686 Linux (no 32-bit `libstdc++_nonshared` in
  the image); those read RAR through 7-Zip. Linux and Windows build; the universal macOS bundle
  never got a runner (item 11 in "Waiting for the Mac" on the branch). The cloud can't download
  the artifacts (blob storage isn't allowed), so the packages were checked in the logs only.
- **ps5upload looked through for ideas on 2026-12-16** (12.4.17 to 13.1.38, at 79a4740d): new
  "From ps5upload (compared 2026-12-16)" items in the roadmap's testing part, M1a, M1, M1c, M2,
  M2b, M5b, M1d and M9. Next look due in a few weeks.
- **Title screens and logos: the draft #88** (`claude/m2-title-screens`, on top of #83; retarget
  after #83): the "Info" window of a known ROM shows libretro's title screen and logo, loaded
  when it opens; `artwork.rs` fetches any `Thumbnail` kind. Not seen in the window (the cloud
  can't reach libretro's thumbnails): the maintainer looks at it on the Linux computer (GBA,
  "Info"), then a test log entry.
- **Discs in archives: the draft #91** (`claude/m2-archived-discs`, on top of #88; retarget
  after #83 and #88): a zip, RAR or 7z with one Wii or GameCube disc (or the discs of one game)
  takes the disc's game ID, so GameTDB's name, the Redump release and the cover; only the first
  4 MiB of the disc are unpacked (`sevenzip::read_start`), release folders of RAR parts are read
  from their first part, `library-archives.json` entries carry a `version` (older ones are
  looked into again). Tried only in the tests; the maintainer scans gamestation on the Linux
  computer, then a test log entry ("Thirteenth pull request" in the roadmap). #74 reads archives
  through `archives::list`/`read` (its helper and `sevenz.rs`, 7-Zip only as fallback):
  whichever of #74 and #91 is merged second adds a `read_start` there, so a disc's start is
  read without 7-Zip too.
- **Documentation with diagrams, merged 2026-12-18 (#90)**: `docs/LIBRARY.md` (a library scan
  from start to window, the walk, reading an item, the data folder's files), CI and stacked
  pull requests in `docs/GIT_WORKFLOW.md`; on #74's branch, BUILDING.md shows what each release
  package holds and how the app reads archives. Update them when that code changes.
- **Next in the cloud** (no Mac needed), in M2: copying a disc in an archive to the drive
  (unpack, then import; "Still open" of the thirteenth pull request), or the other platforms'
  databases, or `unar`/`lsar` when 7-Zip is missing. Anything on the 3DS side (vcinject Link
  14) waits for the maintainer's decision.
- **Branches**: GitHub deletes a pull request's branch when it is merged (seen 2026-11-13).
  Left besides `main`: the branches of the open pull requests (#11, #13, #22, #49, #74,
  #83, #88, #91). A session on
  the maintainer's Linux computer can delete a remote branch (`git push origin --delete`) when
  the maintainer asks for it. The local `feature/task-manager` on the Mac
  goes once #11 is merged. A clone in a cloud session is shallow (50 commits): `git fetch
  --unshallow origin` before comparing old branches with `main`.
- A ROM source or drive that doesn't answer no longer holds up the library scan (#31) or the
  settings (#28). Trying a build on macOS: BUILDING.md (#29).

## Working with the maintainer

- **Merging**: Claude merges its own pull requests without asking, as soon as CI is green, the
  code is quickly reviewed and, where the roadmap says so, the test on the Mac worked.
  Documentation-only: as soon as CI is green. UI code isn't reviewed: if the UI works, it is
  good. Details: [docs/GIT_WORKFLOW.md](docs/GIT_WORKFLOW.md#pull-requests).

- **Reuse code, don't write it twice**: when something should look or work like an existing part
  of the app (e.g. the library like the drive's list of games), extract the existing code into a
  shared component and use it from both places, right in the first commit; parameterise only what
  really differs (the maintainer, 2026-11-13; example: `src/ui/components/game_list.rs` in #71).
- **Code taken over from ps5upload is kept up to date**: the maintainer wants its changes
  checked from time to time and brought over. Before working on such code, and at a handover
  when it wasn't looked at for a while: update the reference (`git -C ~/Repositories/ps5upload
  pull --recurse-submodules`, or read it on GitHub), `git log <noted commit>..HEAD -- <the
  files taken over>` (`engine/crates/ps5upload-unrar`, `engine/crates/ps5upload-core/src/
  rar_helper.rs`, `third_party/unrar`, `third_party/sevenz-rust2`, `LICENSES/UnRAR-*`), bring
  fixes over with credits and note the new commit in the headers and `third_party/README.md`.
- **ps5upload is watched for new ideas too** (the maintainer, 2026-12-13): every few weeks, and
  at a handover when the last comparison is older than that, look through what ps5upload added
  since then and put what this app could use into the roadmap as "From ps5upload" items. The
  date and commit of the last comparison are in the roadmap ("ps5upload as a source of ideas,
  watched", M10); update them each time.
- **A new session only for a new topic**: the sessions compact their context on their own, so a
  long conversation is no reason for a new one (the maintainer, 2026-12-16). Recommend one in a
  line, with what it should start with (branch, pull request, roadmap item), only when the next
  piece of work doesn't need what this session knows (a new milestone, an unrelated topic).
- **Say when something takes long, or run it in the background.** A command that may run for
  more than a minute (the first `cargo build`/`clippy`/`test` in a fresh container takes several
  minutes, a clone, a large download) runs in the background, or is announced in one line before
  it starts ("Build and tests run now, about 5 minutes"). Without a word the session looks frozen.
- The maintainer tests on a Mac with real consoles and drives; cloud sessions can't. What waits
  for the Mac is listed in [docs/ROADMAP.md](docs/ROADMAP.md) under "Waiting for the Mac"; add
  to it whenever a change needs a real-hardware test.

## Where things are

- Plan and milestones: [docs/ROADMAP.md](docs/ROADMAP.md); tests on real hardware:
  [docs/TESTLOG.md](docs/TESTLOG.md).
- How a library scan works, with diagrams: [docs/LIBRARY.md](docs/LIBRARY.md); CI, stacked
  pull requests and the release workflow: [docs/GIT_WORKFLOW.md](docs/GIT_WORKFLOW.md).
- What [vcinject](https://github.com/petter1/vcinject) does and this app doesn't yet (compared
  2026-11-10, both `main`s and every branch): in the roadmap, marked "From vcinject" in M1, M2,
  M2b, M4, M5, M5b, M6 and M9. New in the plan since then: the first install of vcinject Link
  by QR code (M1).
- What [ps5upload](https://github.com/phantomptr/ps5upload) does that this app could learn from
  (compared 2026-11-14 and 2026-12-16): in the roadmap, marked "From ps5upload" (M1a, M1a+, M1,
  M1c, M1d, M2, M2b, M4, M5b, M9, testing); whether to move to a fork of it is in "Open
  questions".
- Branches, commits, pull requests: [docs/GIT_WORKFLOW.md](docs/GIT_WORKFLOW.md). The repository
  is a fork of mq1/TinyWiiBackupManager: `gh` without `--repo petter1/UltimateGameBackupManager`
  may act on the upstream (a pull request landed there by mistake on 2026-11-13, closed). Checks before
  pushing, as CI runs them: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D
  warnings`, `cargo test --locked` (needs Rust 1.98 or newer: `rustup toolchain install stable`).
- AI rules: [AI_POLICY.md](AI_POLICY.md).
