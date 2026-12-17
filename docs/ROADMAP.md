# Roadmap

The master plan for Ultimate Game Backup Manager, as of 2026-11-10. It replaces the phase list
in the README where the two differ.

## Where we are

Done and tried on real hardware (the 3DS "petter1", the iCloud collection and the gamestation drive):

- **Fork**: renamed, credits, AI policy, CI on Linux, macOS and Windows.
- **[Link protocol](LINK_PROTOCOL.md)** for all companion apps, and its Rust client.
- **My Consoles**: finds 3DS consoles running vcinject Link and shows their titles with icons;
  Wii/GameCube drives are devices there too (added once, remembered).
- **Library** (the Games page): the collection from several ROM sources, filtered by platform.
  CIAs, discs, WADs, Wii U titles, ROMs, RAR releases and archives, SD card copies; files only in
  iCloud aren't downloaded. Shows which online console a title is installed on.
- **[Test log](TESTLOG.md)**: every test on real hardware is written down there – device, what,
  who, when, how, why and the result. From now on each milestone counts as done only with an entry.
- **M0 and M0b**: the loose ends, and the own icon, screenshot and README.
- **Tasks (M1a, partly)**: imports, convert, export, scrub and hash run as tasks with progress
  bars; waiting, moving earlier, cancelling and hashing tried, the rest in "Waiting for the Mac".
- **Messages (M1a+, partly)**: the same message is counted instead of repeated, and the Messages
  page lists every message since the start.

## Waiting for the Mac

What cloud sessions can't do: real drives, consoles, the macOS build and its look. In this order;
each item is ticked off here (and gets its test log entry) when done.

1. ~~**M1a, import as tasks** (#5)~~: done 2026-10-31, see the test log (read-only drive tried
   with a read-only disk image; the NTFS wording of the message is still untested).
2. ~~**M0b, own face**~~: done 2026-10-31, see the test log.
3. **M1a, convert, export, scrub and hash as tasks** (#10, merged before the test too): in the
   Toolbox convert a game into RVZ and cancel it halfway (no file left); export two games
   from WiiGames at once (the second waits), move a waiting one earlier; scrub a Wii game with an
   update partition, then cancel a second scrub (the game must still start in USB Loader GX);
   check the hash of a known good dump. Test log entry.
   Partly done 2026-10-31 (see the test log): waiting, moving earlier, cancelling and hashing
   work, and a known good dump (Worms 3D) gives "Hash match". Pausing an import by hand and
   resuming it works (2026-11-09, on a FAT32 disk image). Still open: export, convert, scrub,
   and the hash of a GameCube game on two discs (both discs are hashed since 2026-11-09; the
   message names the disc that doesn't match).
4. **Every later M1a and M1a+ pull request**: try it on the Mac before merging (the stay-awake
   one with a long import and the Mac left alone until it would sleep).
5. **M1c, copy all to drive** (#41): in the library search a small Wii or GameCube game that
   isn't on WiiGames, "Copy all to drive" → one import task; search one that is there → the
   button is gone. Test log entry.
8. ~~**M2, game databases** (#48, #53 and #56 on top of them)~~: done 2026-11-12/13 on Linux
   with the real collection (gamestation, HFS+ mounted read-only; the maintainer agreed that this
   counts in place of the Mac), see the test log. #56 named 14 hacks after other games; fixed
   before merging. Found on the way, for later in M2: zips renamed to `.gba` are read as raw ROMs
   (9 files, #59), and `.7z` isn't read yet (read through 7-Zip since the fifth M2 pull request).
9. ~~**M2, link to the release's entry** (#66)~~: done 2026-11-30 on Linux with gamestation
   (the maintainer asked for it there instead of the Mac), see the test log. CI passed on all
   three systems, macOS after a rerun (the first found no runner).
10. ~~**M2, box art in the library** (#67, #69 and #71)~~: done 2026-11-30 on Linux with
   gamestation (the maintainer looked through GBA in the library, as cards and as a table), see
   the test log.

**From ps5upload** (compared 2026-11-14): its tests have four layers, cheapest first, and the
real-hardware one is one command (`npm run smoke:hardware`): it sends files of several sizes to a
live PS5, checks them and cleans up. The same here (a script for the Mac: one 3DS, the drive)
would turn several of the items above into one run with a log instead of clicking through.

**From ps5upload** (compared 2026-12-16, ps5upload 12.4.17 to 13.1.38), for testing and the builds:
- `scripts/check-test-tmp-leaks.sh` runs the tests with a fresh, empty `TMPDIR` and fails if
  anything is left (leftovers once filled a developer's temp folder with 38 GB); worth it here,
  where tests make fake discs, ROMs and archives.
- Fuzz tests on the parsers found crashes on damaged metadata; here the readers of discs, CIAs,
  WBFS, zips and the SMDH. The Rust version pinned in `rust-toolchain.toml` (CI here needs "1.98
  or newer").
- On the Mac: a first read that waits more than a few seconds for the folder-access prompt stops
  and names the folder (the prompt may be behind other windows); releases signed with the same
  certificate every time, so macOS keeps the folder permissions across updates. On Windows, Smart
  App Control blocking an unsigned helper is named in the message (taken over into #74).

## How the app is meant to work

- **Library and devices are separate.** ROM sources are folders on the computer; devices are
  consoles (over the network) and drives. The library shows what you have, devices show what is on
  them.
- **One entry per game, on its original platform.** The ROM or disc and all injects made from it
  (3DS CIA, Wii U inject) are inside that entry. A game shows the consoles it can be installed on;
  the library can be filtered by that target console.
- **Games are identified, not guessed**: by the checksum of the ROM or disc (also the one inside
  an inject) against imported databases. We don't build our own database.
- **Missing games** are the games in the databases that aren't in the collection.
- **Collections** (series or sets, e.g. all Zelda games) are a database of their own with
  references to games. A game can be in several collections, and a collection can contain games
  you don't have yet.

```mermaid
flowchart LR
  subgraph computer["On the computer"]
    src[("ROM sources<br/>folders, archives")]
    db[("Game databases<br/>No-Intro, Redump, GameTDB …")]
    lib["Library<br/>one entry per game:<br/>ROM or disc and its injects"]
    coll["Missing games<br/>and collections"]
  end
  subgraph devices["Devices in My Consoles"]
    con["Consoles: 3DS, Wii, Wii U<br/>over the Link protocol"]
    drv["Drives and SD cards"]
    more["Later: ES-DE, PS5"]
  end
  src -- scan --> lib
  db -- "identify by checksum" --> lib
  db -- "what exists" --> coll
  lib -- "what you have" --> coll
  lib -- "copy, install (tasks)" --> drv
  lib -- "install (tasks)" --> con
  con -- "what is installed" --> lib
  drv -- "what is on it" --> lib
```

## Milestones

Each milestone ends in something usable. They are in the planned order; sizes are rough
(S = a few hours, M = about one working session like 2026-10-28, L = several).

M1b and M1d keep their names but come after M5b (decided 2026-11-09): M2b, M3, M4, M5 and M5b
all build on M2's databases and can be built and tested mostly without the Mac, while M1b formats
real disks and needs the Mac for almost every step; its trigger (reformatting WiiGames) is done
by hand already. Only M6a needs M1b and M1d, so they come right before it.

How the milestones build on each other (as of 2026-12-16). A solid arrow means "builds on", a
dotted one only "comes after"; green is done, yellow partly done or in open pull requests, grey
dashed waits for hardware nobody here has. Update the colours when a milestone moves.

```mermaid
flowchart TD
  M0["M0 · Loose ends"]:::done
  M0b["M0b · Own face"]:::done
  M1a["M1a · Task manager"]:::partly
  M1ap["M1a+ · Notifications and log"]:::partly
  M1["M1 · Install on the 3DS"]:::partly
  M1c["M1c · Copy many games to a drive"]:::partly
  M2["M2 · Game databases"]:::partly
  M2b["M2b · Explain and repair bad dumps"]:::partly
  M3["M3 · Injects by content"]
  M4["M4 · One entry per game"]
  M5["M5 · Missing games and collections"]
  M5b["M5b · File management"]
  M5c["M5c · ES-DE as a target"]
  M1b["M1b · Prepare SD cards and drives"]
  M1d["M1d · SD cards"]
  M6a["M6a · Softmod wizard"]
  M6["M6 · The rest of the 3DS"]
  M7["M7 · Wii"]
  M8["M8 · Wii U"]
  M9["M9 · Server in Docker"]
  M10["M10 · PS5"]:::waits

  M0 -.-> M0b -.-> M1a
  M1a --> M1ap
  M1a --> M1
  M1a --> M1c
  M1c -.-> M2
  M2 --> M2b
  M2 --> M3
  M3 --> M4
  M2 --> M5
  M4 --> M5b
  M5b --> M5c
  M5b -.-> M1b
  M1b --> M1d
  M1b --> M6a
  M1d --> M6a
  M6a --> M6
  M6 -.-> M7 -.-> M8
  M5b --> M9
  M8 -.-> M9
  M8 -. "Nintendo first" .-> M10

  classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b4332
  classDef partly fill:#fff3bf,stroke:#e67700,color:#5c3c00
  classDef waits fill:#f1f3f5,stroke:#868e96,stroke-dasharray:4 3,color:#495057
```

M9's core without iced isn't drawn as an arrow: it is prepared in every milestone before it.

### M0 · Loose ends (S) – done

- Writing actions check first whether the drive is writable: one clear message ("WiiGames is
  read-only (NTFS, which macOS only reads)") instead of one per file; the drive card shows it.
- The same file in several sources is one entry with "2 copies".
- A drive's games and homebrew are tabs below a bar with the way back to My Consoles.
- The library shows the last scan at once and scans again in the background. (Ignoring folders
  turned out not to be needed: the media folders scan in under a second; the slow part was the
  cold hard disk.)

### M0b · Own face: icon, screenshot, README (S–M) – done

- Icon: the letters "UGBM" in a 2×2 grid, white on a blue–violet rounded square,
  `assets/icon.svg`, chosen by the maintainer instead of drafts. `just icons` (see BUILDING.md)
  makes every size from it: the PNGs, the `.ico`, the macOS iconset and `.icns`, the Linux
  AppDir sizes, the window icon and the About page (#3; the `.icns` made on the Mac).
- Screenshot `assets/screenshot.png`: the My Consoles page with real consoles and drives, used in
  the README and the Linux `metainfo.xml`.
- README: injects section, phase table replaced by a short overview linking here, every project
  it names linked.
- Looked at on the Mac 2026-10-31 (see the test log). At 16 px the four letters blur; the
  maintainer keeps it that way (a 16 px variant with only "U" would be the fix if it bothers).

### M1a · Task manager with progress bars (M) – before M1

**Pull requests, in this order** (each leaves `main` usable):
1. **Core** (#4, merged): `src/tasks/` without iced – tasks with resources and one
   queue per resource, progress with speed and time left, cancel and pause (`TaskControl`),
   retry, reordering, history. Tested, not used by the UI yet.
2. **Import as tasks** (#5, cloud session 2026-10-30, merged): the import queue
   becomes tasks, with progress bars and the bar at the bottom of every page; replaces
   `LongOperationKind::Import`. Imports start when added (no "Start importing" any more); pause,
   cancel (removes what was written) and retry per task; the Tasks page already lists every
   task and the history. Still to try on the Mac with real games (test log).
3. **Convert, export, scrub, checksums as tasks** (#10, cloud session 2026-10-30, merged):
   `LongOperations` is removed; waiting tasks can be moved earlier
   or later on the Tasks page. Still to try on the Mac (test log).
4. **Stay awake** while a task is running (macOS, Windows, Linux) (#7, cloud session
   2026-10-30, merged 2026-10-31): `src/util/keep_awake.rs`, held while `tasks.is_busy()` (a paused task lets go).
   Tried on the Mac 2026-10-31: `caffeinate` runs only while a task runs; the long sleep test
   (item 4 in "Waiting for the Mac") is still due.
5. **Unfinished tasks after a restart**: listed again, to resume or drop. Split off from 3,
   which was big enough; needs the jobs saved in the data folder.
   **From ps5upload** (compared 2026-11-14, see "Open questions"): an upload that stops (dropped
   connection, restart, a full drive) keeps its partial copy; *Resume* compares the sizes of
   what is there with the source and sends only the rest; every file is verified at the end.
   Here a cancelled or failed copy removes what it wrote; resuming copies to a drive and installs
   (with vcinject Link 14's stream install) the same way would save hours on big games.

Every longer action – import, copy to a drive, install on a console, convert, export, scrub,
checksums, downloads, scans, later unpacking and injecting – becomes a **task** in one task manager.
It replaces TWBM's one slot per kind of action (`LongOperations`) and its separate import queue.

- **Progress bars** with bytes and percent, speed and time left, for every task; the 3DS shows its
  own bar during installs, as vcinject Link already does.
- **In parallel where it makes sense**: tasks run side by side, but each *resource* – a drive, a
  console's connection (vcinject Link serves one at a time), the network – has its own queue, so
  two copies to the same disk don't slow each other down, while a copy to WiiGames and an install
  on the 3DS run at the same time.
- **Control**: pause, cancel (cleaning up half-written files), retry a failed task, change the order
  of waiting tasks.
- **Where to see it**: a compact bar at the bottom of every page (number of running tasks, overall
  progress), opening the task manager page with the list: running, waiting, done, failed with
  the reason. Finished tasks stay in a history until cleared.
- **After a restart**: unfinished tasks are listed again and can be resumed or dropped.
- Built on iced's `Task::sipper`/streams for progress, with a cancel token per task; the existing
  import, convert, export, scrub and hash code reports progress through it.
- **The computer stays awake while data moves**: as long as a task copies, installs, imports or
  downloads, the app keeps the computer from going to sleep from idleness (macOS: an IOKit
  power assertion like `caffeinate -i`; Windows: `SetThreadExecutionState`; Linux:
  `systemd-inhibit`/the portal's Inhibit), and lets go when the last such task ends. The screen may
  still turn off. Found while 116 Wii games were imported to the WiiGames drive.

**From ps5upload** (compared 2026-12-16, ps5upload 12.4.17 to 13.1.38):
- **Check while writing**: big files are read back while they still arrive, with back-pressure
  when the check falls behind; a 16 GB copy with the check took 122 s instead of 203 s, and a
  resumed copy doesn't check again what was checked. Here: copies to drives and SD cards checked
  in the same pass, not a second one.
- **Task rows that explain themselves**: speed, elapsed and left; "Stalled" after 15 s without
  progress, and a transfer without data for 15 minutes ends saying where it stopped; retrying one
  failed task doesn't start the whole queue; stopped isn't failed; an install that couldn't be
  confirmed is "unconfirmed", not done; a double click can't start a task twice; one failure
  doesn't stop a batch, and its end lists what failed and why.
- **In use by**: one list of what tasks use; deleting or moving a file a task copies is refused
  naming the task, and clean-up skips it (for M5b's clean-up and organize).
- **Half-written files**: each download notes its own `.part`; ones a crash left are removed at
  the next start once unchanged for 10 minutes; a user's own `.partial` is never touched.
- **Saved state that survives damage**: a damaged settings or history file is set aside as
  `<name>.bad-<time>` and that part starts fresh; the shared settings file records its format
  version and is replaced in one step (here: `config.json`, `library.json`, saved tasks).

A task's states, as `src/tasks/manager.rs` has them:

```mermaid
stateDiagram-v2
  [*] --> Waiting: added
  Waiting --> Running: its resources are free
  Running --> Paused: pause
  Paused --> Running: resume
  Running --> Done
  Running --> Failed
  Waiting --> Cancelled: cancel
  Running --> Cancelled: cancel, removes what it wrote
  Paused --> Cancelled: cancel
  Failed --> Waiting: retry, at the end of the queue
  Cancelled --> Waiting: retry
  Done --> [*]
  note right of Paused: keeps its resources, so nothing else writes to a half-written file
```

One queue per resource: tasks that share a resource wait for each other, the others run side by
side (an example):

```mermaid
flowchart LR
  subgraph drive["Drive WiiGames"]
    direction TB
    d1["Import A · running"] --> d2["Import B · waiting"] --> d3["Export C · waiting"]
  end
  subgraph console["Console petter1"]
    direction TB
    c1["Install CIA · running"]
  end
  subgraph network["Network"]
    direction TB
    n1["Download · running"]
  end
```

### M1a+ · Notifications and log (S–M)

TWBM's notifications are toasts in the window that pile up (one per error, e.g. hundreds of
"Read-only file system"). Rework them together with the task manager:

- **The system's notifications** for what matters while the app is in the background: a task
  finished or failed, a console came online, an update is ready (macOS: User Notifications;
  Windows: toast notifications; Linux: the freedesktop notification spec). Can be turned off.
- **An own notification center** in the app: all messages in one list, grouped (many errors of one
  task are one entry with "and 245 more"), with time, source (task, console, drive) and a link to
  what they are about.
- **The log in the same place**: choose a level – errors, warnings, info, debug – and the center
  shows the log lines of that level next to the notifications, searchable and exportable as a file
  for bug reports. The log is also written to a file in the data folder.

First step (#20, 2026-10-31): the same message again is counted in one toast ("245×") instead of
shown again; the log file (`log.txt`, already there) gets every one. Merged; works on the Mac
(2026-10-31, see the test log).

Messages page (#24, 2026-10-31, on top of the first step, merged): every message since the start (the
last 1000; runs of the same one are one entry), newest first, a filter "Only warnings and
errors", a search field, "Open log file". Works on the Mac (2026-10-31), the search not tried
yet. Still open: the source (task, console, drive) with a link to it, grouping different errors
of one task, log levels with debug lines, export.

**From ps5upload** (compared 2026-11-14): *Bug Report* gathers the app's and the consoles' logs of
a chosen time into one `.zip`, with addresses, serial numbers and keys removed, ready to post. Here
it would be the Messages page's export, with the log file, the Link log and the paths of the ROM
sources shortened.


### M1 · Install on the 3DS over Wi-Fi (M)

Not built yet, and vcinject has it (compared 2026-11-10, see "From vcinject" below): **the first
install of vcinject Link** on a 3DS that doesn't run it yet – the app serves the CIA over HTTP and
shows a QR code that FBI scans (vcinject's `serve.py`). Without it a new 3DS still needs vcinject
once. The same way installs any CIA on a console without vcinject Link. And **installing on every
online 3DS at once**, not one console per click.

- "Install" on a CIA in the library: choose the 3DS; it runs as a task (M1a), with progress on the
  computer and on the 3DS.
- Delete and launch titles from the console's title list.
- Offer the update of vcinject Link when it is older than the app expects.
- **From ps5upload** (compared 2026-12-16, ps5upload 12.4.17 to 13.1.38):
  - Installing several packages lists them with their total size, base game first, then update,
    then DLC, each its own task; each package shows "Installed", "Older than installed" or
    "Reinstall" against what the console has (here: CIAs against `consoles.json`).
  - Updating the companion: a notice with a button; automatic sends only while nothing runs on
    the console, a few per hour, never an older version over a newer one; the new copy waits
    until the old one has stopped.
  - Consoles that are off get a small check, less often after a minute; drops again and again
    within minutes give a note with likely causes (USB 3 drives disturb 2.4 GHz Wi-Fi).

### M1c · Copy many games to a drive (S)

- "Copy to drive" in the library for a selection, a platform or a whole source folder, not one game
  at a time; files over 4 GiB are always split for FAT32 (`.wbfs` + `.wbf1` …), as the drive import
  already does. Found when copying the WBFS backup to the freshly formatted WiiGames drive, where
  the Finder refuses files over 4 GiB.
- First step (#41): "Copy all to drive" in the library's title bar copies the Wii and GameCube
  discs shown (so a platform, or what the search finds), skipping those already on the drive and
  those only in the cloud, naming the files it can't read, and copying nothing when the files
  together are bigger than the drive's free space. Games already waiting in the task list are
  skipped (#36). Still open: a selection, a whole source folder.
- Copying never takes macOS leftovers along (`._*` with the AppleDouble magic, `.DS_Store`,
  `.Spotlight-V100`, `.fseventsd`, `.Trashes`, `.TemporaryItems`; see "macOS leftovers" in M5b),
  neither to a drive nor into a library folder.
- **From ps5upload** (compared 2026-11-14): a RAR, 7z or ZIP is unpacked on the way to the
  console or drive, nothing extracted to the computer's disk first; a job that won't fit is
  refused up front, counting what is already there (here: the drive's free space is checked, a
  game partly there isn't counted).
- **From ps5upload** (compared 2026-12-16, ps5upload 12.4.17 to 13.1.38):
  - **A target that is already there**: Replace, Resume, Merge or Another folder; files keep
    their modified time, so copying the same folder again skips files of the same size and time.
    On a target that ignores case (FAT32, exFAT) two names that differ only in capitals stop the
    copy and are named, instead of one silently winning.
  - **Free space per target**: a warning under about 1.2 times the size needed, every possible
    drive listed with its free space, GB against GiB explained (the Wii and the SD card count in
    GiB, the Finder in GB).
  - **Choose files in an archive**: what a zip, 7z or RAR holds, with checkboxes (a game with its
    update and DLC CIAs, a zip of several ROMs).
  - **Free the archive's space while unpacking** (off by default): after checking the whole
    archive, each volume is deleted once everything in it is out; for unpacking on a nearly full
    drive.

### M2 · Game databases (M)

- Import and keep up to date: libretro-database (No-Intro, Redump), GameTDB (Wii, GameCube,
  Wii U, 3DS), 3dsdb and WiiUBrew title lists – only the platforms we support, compacted.
- **The app ships the databases and updates them.** It keeps working when a source is down.
  - Every build pulls the current databases.
  - A snapshot lives in the repository, so that a `git clone` brings current databases along and
    a build works offline; the build uses it when it can't download, and refreshes it when it can.
  - At run time the app checks for newer databases and falls back to the shipped ones.
- Identify every library entry: by checksum (for RAR releases from the RAR headers), by title or
  game ID, by name as a last resort.
- RAR is read and unpacked with an external **7-Zip** (`7z`, `7zz` on macOS; on every platform,
  handles RAR5), falling back to `unar`/`lsar` when only that is installed. The unrar library's
  license doesn't fit GPL, so it isn't linked.
- **From ps5upload** (compared 2026-11-14): RAR without an installed 7-Zip. ps5upload keeps UnRAR
  out of its GPL program in a separate small executable (`ps5upload-unrar`: only its own code,
  under a GPL exception for UnRAR, and UnRAR), which the app starts and talks to over pipes.
  The same here would make 7-Zip and `unar`/`lsar` unnecessary; the exception is needed only for
  that helper's own code, not for TinyWiiBackupManager's. Replaces the `unar`/`lsar` fallback.
- Real names for the ~700 entries that are only a title ID today.
- **From ps5upload** (compared 2026-12-16, ps5upload 12.4.17 to 13.1.38):
  - **A rule book for the scan, with shared test cases**: `docs/library-rules.md` says what an
    item is, which folders are walked, how parts make one game, what a duplicate is; each odd
    layout from a real report is a case file (`tests/library-cases/*.json`) with the items and
    games expected. Here: Redump, then GameTDB, then the file; vWii; Loadiine packs; every odd
    folder of the real collection as a case.
  - **Scanner rules**: never walk `#recycle`, `@eaDir`, `#snapshot`, `System Volume Information`,
    `lost+found`; a split archive (`.7z.001`, `.part1.rar`, `.r00`) is one item; walk 12 levels
    and say when something lies deeper; each top folder gets its own share of the budget; a
    source that drops mid-scan keeps the last result; an unreadable item is "not known yet" and
    read again at the next scan.
  - **Archives safely**: paths with `..` refused, crafted archives that would hang or fill memory
    refused, passwords never kept in a saved file and wiped after use.
- From vcinject (compared 2026-11-10), for the ROMs of the older consoles (Game Boy to Mega Drive):
  - The library remembers each file's checksum (CRC32, SHA-1) and cartridge serial, so a renamed or
    moved file is recognised without being read again (today: name and size), and the game info
    shows them with a link to the release's entry in the libretro database.
  - Zipped ROMs (one game per .zip) are read like unpacked ones.
  - **Artwork**: box art, title screens and logos from the libretro thumbnails, matched by
    checksum; ROM hacks and games missing there from RetroGamesNexus, Pokémon hacks by the name in
    their own text (vcinject's `romtext.py`); GameTDB for 3DS and Wii U retail titles. Covers are
    kept for good and refreshed by ETag; a first download of all covers shows progress and can
    carry on at the next start.
  - **Descriptions** in the user's language from RetroGamesNexus or Wikipedia (`about.py`), also
    for games that are missing.

How a library item gets its name, as built by the pull requests below (2026-12-16):

```mermaid
flowchart TD
  item["Library item"] --> kind{"What is it?"}

  kind -- "ROM, also a .zip, RAR<br/>or 7z with one ROM" --> cache{"Known in<br/>library-checksums.json?<br/>path, size, time"}
  cache -- no --> read["Read once:<br/>SHA-1, CRC32, serial"] --> look
  cache -- yes --> look{"No-Intro list of its platform:<br/>SHA-1, then CRC32, then serial"}
  look -- found --> nointro["No-Intro name, good dump,<br/>link to libretro-database, box art"]
  look -- "not found" --> file["The file's name"]

  kind -- "Wii or GameCube disc" --> redump{"Redump name for the game code,<br/>and GameTDB doesn't name<br/>the game ID differently?"}
  redump -- yes --> rname["Redump name"]
  redump -- "no: hacks, custom discs" --> tdb{"GameTDB name?<br/>twbm_idmap"}
  tdb -- yes --> tname["GameTDB name"]
  tdb -- no --> disc["The disc header's name"]

  kind -- "Wii U product code<br/>WUP-P-…" --> wiiu["GameTDB's wiiu.txt,<br/>(v400) and (DLC) kept"]
  kind -- "vWii title<br/>WUP-N-…" --> rname

  kind -- "bare title ID" --> folder{"A folder above<br/>names it?"}
  folder -- yes --> fname["The folder's name"]
  folder -- no --> meta["meta.xml in its own archive<br/>or a Loadiine archive nearby"]
```

How the lists stay current at run time (second, seventh and eighth pull request):

```mermaid
sequenceDiagram
  participant App
  participant Data as Data folder: databases/
  participant Lr as libretro-database on GitHub
  participant G as GameTDB
  Note over App,Data: At start, per list: the newer of the shipped and the downloaded one
  loop Once a day, and at the next start after a failed download
    App->>Lr: DAT, with the ETag of the last download
    alt unchanged
      Lr-->>App: 304 Not Modified
    else changed
      Lr-->>App: 200 and the DAT
      App->>App: compact to CRC32, SHA-1, serial, name
      App->>Data: note each game's line, keep the list if its version is newer
      App->>App: look the library's ROMs up again, say which lists got newer
    end
    App->>G: Wii U list, no ETag
    G-->>App: wiiu.txt
    App->>Data: keep it only if its titles differ and it is newer
  end
  Note over App,G: Without a network nothing is said, the shipped lists keep working
```

**First pull request** (2026-11-10, branch `claude/nifty-hamilton-g6dclr`): the No-Intro lists of
Game Boy, Game Boy Color, Game Boy Advance, NES, SNES and Mega Drive from libretro-database,
compacted to CRC32, SHA-1, serial and name (`assets/databases/no-intro/`, 1.9 MB of text for
about 21,000 dumps, so no Git LFS; `scripts/update-databases.py` refreshes them, built into the
app with `include_str!`). `src/romdb.rs` identifies a ROM by SHA-1, then CRC32, then serial (only
when every dump with that serial is the same game, so placeholders like the Mega Drive's
"00000000-00" identify nothing). The scan reads each ROM once: checksums and serial per file in
`library-checksums.json` next to `library.json`, found again by path, size and time of the last
change, and by size and time alone for a renamed or moved file. ROMs with the same SHA-1 are one
entry with copies, also zipped and unzipped. A zip with exactly one ROM is that ROM. The library
shows the release's name and "good dump", the checksums in a tooltip. Still open for M2: the
build and the app refreshing the lists themselves, the link to the release's entry, the other
platforms and sources (Redump, GameTDB, 3dsdb, WiiUBrew), RAR, artwork and descriptions.

**Second pull request** (2026-11-10, branch `claude/kind-cori-0fsoio`, on top of the first): at
run time the app checks for newer lists and falls back to the shipped ones. Once a day (and at
the next start when a download failed) it asks libretro-database for the six DATs with the ETag
of the last download, so an unchanged list costs a `304`; a changed one is compacted in Rust the
same way as `scripts/update-databases.py` (a test compares both on the real DATs) and kept in
`databases/no-intro/` in the data folder when its version (a date) is newer than the one in use.
At start the app uses, per list, the newer of the shipped and the downloaded one; after an
update it looks the library's ROMs up again and says which lists got newer. Without a network
nothing is said. Still open: the build refreshing the snapshot (see below), the link to the
release's entry, Redump/GameTDB and the other platforms, RAR, artwork, descriptions.

**Third pull request** (#56, 2026-11-12, branch `claude/quick-help-dhxs0v`, on top of the second): the
Redump lists of Wii and GameCube from libretro-database (`assets/databases/redump/`, 650 KB),
shipped and refreshed like the No-Intro ones; downloaded lists now live in `databases/<source>/`
in the data folder, the state in `databases/state.json`. Their serials carry the game code (`RVL-
RMGP-EUR`), so the library names a Wii or GameCube disc by its game ID without reading it ("Super
Mario Galaxy (Europe, Australia) (En,Fr,De,Es,It)"), the discs and revisions of a game as one
name; 54 of about 5,200 game codes have several names (other regions on one code), which leave
only the title they share, or no name for 5. The hash task names the release on a match ("SHA1 is
well known as Worms 3D (USA) (En,Fr)"). Still open: GameTDB for the 3DS and Wii U titles, the
link to the release's entry, the build refreshing the snapshot, RAR, artwork, descriptions.

**Fourth pull request** (#58, 2026-11-13, branch `claude/library-names`): names in the library
for what Redump doesn't name. A Wii or GameCube disc (or an archive with a game ID) without a
Redump name, mostly hacks and custom discs, takes GameTDB's name (`twbm_idmap`, which the
drive's games already used) in place of the disc header's internal one ("Guitar Hero III Custom :
Queen" for "Guitar Hero Queen"); the order is Redump, GameTDB, the disc. Items that are only a
title ID take the name of a folder above them: one with `[<title ID>]` in its name, else one
that starts with a platform (`n64_…`, `wiiware_…`), else the nearest one that holds only this
title; never past a platform's folder or a pack of several titles. On the real collection
(2026-11-13): 57 of 100 bare title IDs named, 43 left (packs and injects straight in a
platform's folder; their names are inside the RARs).

**Fifth pull request** (2026-11-13, branch `claude/m2-7zip-archives`): RAR and 7z through an
external 7-Zip (`src/library/sevenzip.rs`: `7zz`, `7z` or `7za` from `PATH`, Homebrew's folders on
macOS, `Program Files` on Windows; listed with `l -slt`, read with `e -so -spd`, never a prompt). A
RAR or 7z in a folder of a platform with a game database that holds exactly one ROM is that ROM
(checksums and copies as for a zip). An item that is only a title ID, after the folders, takes the
name from a `meta.xml` (`longname_en`) in its own archive or in an archive up to three folders up:
the packs keep their installable titles (NUS: encrypted `.app`, no name readable) next to a
Loadiine RAR with `meta/meta.xml` per title. Archives named after a title ID (thousands of
injects) aren't opened for a ROM; what an archive holds is kept in `library-archives.json` by
path, size and time of the last change. On the real collection: 42 of the 43 bare title IDs
named, the one left an NUS inject straight in `NDS/`; the two `.7z` GBA hacks read as ROMs; 7
archives opened. Still open: `unar`/`lsar` when 7-Zip is missing, unpacking a RAR release for
copying or installing, checksums from the RAR headers for discs in RARs (none in the collection).

**Sixth pull request** (2026-11-13, branch `claude/m2-gametdb-wiiu`): GameTDB's list of Wii U
titles (`assets/databases/gametdb/wiiu.txt`, 83 KB, kept as GameTDB has it; refreshed by
`scripts/update-databases.py`, not yet by the app at run time). A Wii U release folder, RAR or
title folder named by its product code (`WUP-P-AF6P`) takes GameTDB's name for the code, with what
follows the code in brackets (`(v400)`, `(DLC)`); a vWii title or forwarder (`WUP-N-RMCP`,
`WUP-N-GALP`) takes the Redump name of the Wii, else GameCube, game with that code. On the real
collection: 109 of 110 named, `WUP-P-HITS` isn't in GameTDB. 3DS: the CIAs have their names from
the SMDH, and there are no cartridge dumps in the collection, so GameTDB's 3DS list waits until
cartridge dumps (`.3ds`, `.cci`) are read. Still open: the app refreshing GameTDB's list, the
link to the release's entry, artwork, descriptions.

**Seventh pull request** (2026-11-13, branch `claude/m2-release-link`): the link to the release's
entry. A ROM identified by checksum shows "libretro-database" next to "good dump"; it opens the
release in its DAT on GitHub (libretro has no game pages; vcinject links the same way). The line
can't be in the shipped lists (every new game upstream would move all lines after it, and a list
update would change the whole file), so the check for newer lists notes the line of each game
(`databases/<source>/<list>-lines.tsv`) whenever it downloads a DAT, and downloads a DAT again
when that file is missing; until then the link opens the DAT at the top. No link for NES ROMs:
GitHub doesn't show that DAT (3 MB). On the real collection the line was right for all 125
identified ROMs. Still open: the app refreshing GameTDB's list, artwork, descriptions; a link
for Wii and GameCube discs (the game info has the Redump name only by game ID, without disc and
revision).

**Eighth pull request** (2026-11-13, branch `claude/m2-gametdb-refresh`, on top of the seventh):
the app refreshes GameTDB's Wii U list at the daily check. GameTDB sends no ETag and its version
is the time of the request, so the list (about 80 KB) is downloaded at every check and kept in
`databases/gametdb/wiiu.txt` only when its titles differ from the list in use and it is newer;
only then the app says so ("GameTDB - Wii U (2026.11.13)"). Names from it apply from the next
library scan (every start), since Wii U names are made by the scan. Tried 2026-11-13 on Linux:
the check asked GameTDB, whose titles were the shipped ones, so nothing was kept or said. Still
open: the build refreshing the snapshot, artwork, descriptions.

**Ninth pull request** (2026-11-13, branch `claude/m2-artwork`, on top of the eighth): box art
for the ROMs identified by checksum, from libretro's thumbnail server
(`src/library/artwork.rs`), shown in place of the platform's icon in the library. Looked up by
the release's name; the server's names lag behind the lists' ("Metroid - Zero Mission (USA)" for
today's "(USA, Australia)", "Mega Man Battle Network" without the dash), so when the name isn't
there the folder's listing (about 2 MB, kept a month) gives the picture of the same title with
the most tags in common, not a Virtual Console or beta one. Downloaded one after the other after a
scan, made 256 pixels at most and kept as JPEG (about 30 KB; `image` gets its `jpeg` feature) in
`covers/libretro/<list>/Named_Boxarts/` in the data folder; a picture the server doesn't have is
asked for again after a month; without a network the downloads stop at the first error. On the
real collection: all 125 identified ROMs got their box art (5 through the listing), 4 MB. Still
open: title screens and logos, the game info showing them larger, Wii and GameCube discs in the
library (GameTDB's covers, as the drive's games have), RetroGamesNexus for hacks, a first
download of all covers with progress, descriptions.

**Tenth pull request** (2026-11-13, branch `claude/m2-library-cards`, on top of the ninth): the
library takes the design of the games on the drive (the maintainer's wish): as a grid, cards of
169.5 pixels exactly as `game_card` (tag, game ID or a 3DS title ID's unique half or a ROM's
serial, size; the cover 96 pixels high, the platform's icon when there is none; the title;
"Info", the release in libretro-database, then "Copy to drive", a check mark where the game is
already, or "Show in its folder"); as a table, a row per item with the same buttons. Grid or
table is the drive's setting (`view_as`); the search is the drive's search bar. "Info" opens a
window like the game info (`src/ui/modals/library_info.rs`): title, path, system, kind, size,
ID, the database's verdict, CRC32 and SHA-1, copies, where it is, the cover 200 pixels high,
the release's link and "Copy to drive". The cards, rows, grid and table are one component for both pages
(`src/ui/components/game_list.rs`); `game_card` and `game_row` of the drive's games use it too. Sizes in the lists always have
one decimal (`src/util/size.rs`), and a card shows ID and size on two lines, so all are the same
height. The flat box art is shown as a box seen at an angle, like GameTDB's `cover3D` of the
drive's games (the maintainer's wish): `src/library/box3d.rs` puts the front in perspective and
a darker spine (the picture's left edge, the silver strip of a GBA box) on the left, with a
transparent background, when the library loads (in the background, from the kept JPEGs first,
so also without a network); kept as PNGs the boxes were 17 MB for 125, so they aren't kept. Seen on the maintainer's Linux computer with the real
collection, both views and the info window; this is the "game info showing them larger" of the
ninth pull request's open points, for ROMs.

**Eleventh pull request** (2026-11-30, branch `claude/m2-library-disc-covers`, on top of the
tenth): Wii and GameCube discs in the library show GameTDB's `cover3D`, as the drive's games do,
through the drive's own code (`src/games/covers.rs`: `cover_path`, `cover_urls`) and in the same
file (`covers/<game ID>.png`), so a game on the drive and in the library loads it once. What a
library item shows is an `Art` (`src/library/artwork.rs`): a release's box art from libretro or
a disc's cover by game ID; a cover GameTDB doesn't have is asked for again after a month, as a
box art is. The discs' covers load first, then the box art, and each server is left at its first
error only, so one being down doesn't keep the other's pictures away. Found on the way
(2026-11-30): libretro's thumbnail server answered 404 for every folder for a while, and each
box art was noted as missing for a month; a folder that is gone or lists nothing is now an error,
so the next scan asks again. On the real collection: 124 game IDs, 120 covers, 4 not on GameTDB
(all four custom Guitar Hero discs with made-up IDs). Still open: archives (RAR/7z) of discs, whose
game ID isn't read; title screens and logos.

**Twelfth pull request** (2026-12-16, branch `claude/m2-title-screens`, on top of the eleventh):
title screens and logos. The box art code (`src/library/artwork.rs`) now fetches any of
libretro's kinds of picture (`Thumbnail`: `Named_Boxarts`, `Named_Titles`, `Named_Logos`), with
the same search under an older name, the same month before asking again for one the server
doesn't have, and kept in `covers/libretro/<list>/<kind>/`: box art as a JPEG of 256 pixels as
before, title screens and logos as PNGs (title screens are pixels a JPEG blurs, logos are
transparent), as the server has them unless larger than 512 pixels. They aren't loaded after a
scan, only when a ROM's "Info" opens (`Message::GotLibraryExtras`, kept for the session in
`LibraryState::extras`); the window then shows the title screen 144 pixels high, drawn with
nearest-neighbour so the pixels stay sharp, and the logo 60 high, and grows to 560 pixels. Tried
only in the tests: the cloud session can't reach libretro's thumbnail server, so whether every
list has a `Named_Logos` folder, and how the window looks, is for the maintainer to see on the
Linux computer (filter GBA in the library, open "Info"). A list without the folder shows no logo
and asks again at the next "Info".

**Thirteenth pull request** (2026-12-17, branch `claude/m2-archived-discs`, on top of the
twelfth): discs in archives. A zip, RAR or 7z with one Wii or GameCube disc in it (or the discs of
one game, `Disc 1.iso` and `Disc 2.iso`: names that differ only in digits) takes the disc's game
ID, so it gets GameTDB's name, the Redump release and the cover like an unpacked disc; the header
also says whether it is Wii or GameCube, wherever the archive is. Only the first 4 MiB of the disc
are unpacked (`sevenzip::read_start` stops 7-Zip there; zips with the `zip` crate), enough for
the header of every format `wii-disc-info` reads, GCZ's block table included. A release folder of
RAR parts without a game ID in its names is read from its first part. Archives in a Wii or
GameCube folder are looked into now (before, only those of platforms with a ROM list), and what
was found is kept in `library-archives.json` with the disc; entries written before (no
`version`) are looked into once more. An archive with discs of several games stays an archive,
and one of a disc isn't a "drive game": copying it to the drive needs unpacking it first (not
built). Tried only in the tests (fake discs in zip, 7z, and a 7z under a RAR part's name, as
7-Zip can't write RAR); on the real collection, discs in archives are rare (the scan of
2026-11-12 found none in RARs), so the maintainer's scan on the Linux computer shows what it
finds. Still open: copying an archived disc to the drive (unpack, then import).

### M2b · Explain and repair bad dumps (M) – after M2

Today the game info's "SHA1" button only says "Hash mismatch" (a dump's SHA-1 against the Redump
list). A hash can't repair anything, but most mismatches aren't damage, and real damage can often
be fixed from a second copy, which the library knows about.

- **Say why it doesn't match**, instead of only "mismatch":
  - *shortened*: the update partition was removed or the game was scrubbed. The game works; the
    dump can't match Redump again without that data.
  - *damaged*: each 32 KiB block of a Wii partition carries SHA-1s of its data (the H0–H3
    tables); checking them names the bad blocks, as Dolphin's "Verify" does. GameCube discs have
    no such tables, so for them only the whole hash is known.
  - *other version*: a hack, another region or revision; with M2 the databases say which.
- **Repair from another copy**: when the library has the same game twice (e.g. WiiGames and
  gamestation), take the good blocks from each, and keep the result only if its hash is in the
  Redump list. Never overwrite the original; write a new file. Without a second copy the only way
  is a new dump from the disc.
- **From ps5upload** (compared 2026-12-16): a bad copy in plain numbers ("56,116 of 1,529,208 blocks don't match
  (3.7%, about 3.43 GB)"), the technical lines under Details; and a "Something wrong?" check per
  game that runs the usual reasons in order, each OK, problem or can't tell, with what to do.
- Maybe later: put a removed update partition back from another game of the same region whose
  partition is byte-identical.
- Both discs of a GameCube game on two discs (`game.iso` and `disc2.iso`) are hashed, and the
  message names the disc that doesn't match (2026-11-09).
- A Redump-exact dump does match: Worms 3D [GWME51] (GameCube ISO on WiiGames, the same as the
  Redump-named one on gamestation) gives "Hash match" (2026-10-31). Every WBFS on WiiGames tried
  gave "mismatch". Read with nod on 2026-10-31: 32 of the 48 Wii WBFS on WiiGames have no update
  partition (*shortened*); the message now says so (#38). The other 16 have one and still don't
  match, e.g. Disney Planes Fire & Rescue [SQQPVZ]: SHA-1 `f0bce155…` against Redump's
  `28cacd91…` (Europe) – damaged, zeroed update partition or a nod reconstruction issue.
- The H0–H3 check doesn't work on WBFS as it is: nod's `PartitionOptions::validate_hashes`
  reports a bad H3 or H0 hash in the first megabytes of almost every WBFS on WiiGames (tried on
  5 on 2026-10-31), most likely where WBFS left out unused block groups. It has to skip the
  groups the image doesn't store, or it only works on full ISO/RVZ dumps.
- **ROMs of the handhelds** (from vcinject's `dumpdb.py`, compared 2026-11-10): besides the
  No-Intro checksums, Game Boy, Color and Advance ROMs are checked against the database of
  [FlashGBX](https://github.com/lesserkuma/FlashGBX) (the cartridge by its header, then CRC32 and
  size). A ROM is *verified*, *differs from the known dump* or *unverified* (in no list: hacks,
  translations, homebrew).

### M3 · Injects by content (M–L)

- Find the ROM or disc inside an inject and identify it by its checksum:
  - 3DS GBA VC: ExeFS `.code` = ROM + footer with the ROM size.
  - 3DS forwarders (SNES, NES, GB …): the ROM in the RomFS.
  - Wii U, unpacked: `.z64` (N64), `rom.zip` (DS), ISO (GameCube), `.nfs` (Wii).
  - Wii U as WUP (encrypted): needs the Wii U common key, entered once by the user; never shipped.
  - Wii U GBA (`alldata.psb.m`) and NES/SNES (inside the `.rpx`): later.
- Extract the ROM out of an inject again.
- RAR releases are unpacked for this in the background, once, and the result is cached.

### M4 · One entry per game (M)

- The library groups files and injects under their game.
- **From ps5upload** (compared 2026-11-14): one grid with every game once – the copies in the
  folders grouped with their updates and DLC, what each console has installed, the games on its
  drives – and everything about a game on its page. Here: Wii U updates (`(v400)`) and DLC, 3DS
  updates and DLC CIAs, under their game.
- Game view: files, injects, where it is installed, "installable on" (GBA → 3DS, Wii U; GameCube
  → Wii with Nintendont, Wii U; Wii → Wii, Wii U; N64, DS, SNES … → Wii U).
- Filter by target console.
- Language versions and copies of a game are one entry too ("3 versions"), with a menu to pick
  the one to use and the regions as small labels on the cover (DE, US/EU, JP, "DE×2"), as vcinject
  does. Copies of the same release are flagged, bit-identical or not.

### M5 · Missing games and collections (M)

- Per platform: have / missing, from the databases.
  As in vcinject: a region filter, "owned X of Y",
  the covers of missing games greyed out, *Owned first* and *Only series I own*.
- Collections: their own file in the data folder with references to game IDs; create, edit, add
  games; progress per collection ("Zelda: 14 of 19").
- Series are suggested from the database names, as vcinject's `library.series` does ("Pokemon -
  Emerald Version" and "Pokemon Mystery Dungeon" → "Pokemon", with exceptions like "Mario Andretti
  Racing"); "missing" leaves out betas, hacks, BIOS and the like, as vcinject's catalog does.
  Port both.
- Name matching alone isn't good enough for series ("The Legend of Zelda", "Zelda II" and "Link's
  Awakening" are one series; "Metroid" and "Super Metroid" too). So: keep the name heuristic, and
  add a hand-made list of important series (Mario, Zelda, Pokémon, Metroid, Kirby, Donkey Kong …)
  with their games' IDs, which wins over the heuristic.
- Research before building: better sources for series (e.g. Wikidata's "part of the series",
  IGDB's franchises, MobyGames groups – licenses and offline use to check).

### M5b · File management (M–L)

Builds on identified games (M2) and one entry per game (M4). Everything that moves, renames or
deletes files runs as a task (M1a) and shows a preview first.

**Folder structure, configurable**
- Per ROM source a **layout** as a template with placeholders, e.g.
  `{platform}/{title} [{region}]/{title}.{ext}` or `{platform}/{series}/{title} ({id})`, with
  presets for common layouts (No-Intro names, one folder per game, USB loader layout `wbfs/`).
  Separate layouts for ROMs, injects, saves and archives (RAR, ZIP) where wanted.
- **Organize** a source into its layout: the app shows a dry run – what moves where,
  which names change, conflicts (two files for one target, names too long for FAT32) – and only
  runs after confirmation. Every run is logged and can be undone from that log.
- **Clean up**: find duplicates (same checksum), empty folders, leftovers (`.part`, unpacked RAR
  caches, macOS `._` files), unidentified files; each as a list to review, nothing is deleted
  silently. Deleted files go to the system's trash where there is one.
- **macOS leftovers on every system** (the maintainer, 2026-11-30): a drive or folder that was on
  a Mac carries AppleDouble files (`._RUYP99.wbfs`, `._game.iso`, also `._<folder>`) and
  `.DS_Store`, `.Spotlight-V100`, `.fseventsd`, `.Trashes`, `.TemporaryItems`. The scan already
  skips names starting with a dot, but Dolphin and ES-DE list `._*.wbfs`/`._*.iso` as broken
  games (93 of them in the Wii and GameCube folders on the maintainer's Linux computer, copied
  from WiiGames). So the scan of a library or drive counts them and shows "N macOS leftovers",
  and "Clean up" removes them on Linux and Windows too, not only through `dot_clean` on macOS
  (the toolbox today). A `._` file is removed only when it starts with the AppleDouble magic
  `00 05 16 07` (they are usually exactly 4096 bytes; size alone isn't enough), so a real game
  file is never touched; the folders above only by their exact names.
- **From vcinject** (compared 2026-11-10): *Zip* packs every unpacked ROM into its own .zip next
  to it (the original is deleted only after its zip was verified); *Names* renames identified ROMs
  to their release name; a ROM can be marked as *self-dumped*.
- **From ps5upload** (compared 2026-12-16): "Choose the copy to keep" lists each copy with kind, size and place,
  keeping one by itself only when they are identical; Organize checks each file again just before
  moving it and has "Undo last organize"; removed copies go to an app trash on the same drive,
  restorable for 7 days; a source goes to the trash only after every byte of its copy was read
  back.
- The layout of devices (drives, SD cards) stays what the console expects (M1b); the layout here
  is for the collection on the computer.

**Backup rules**
- Rules per platform, source, collection or single game: *what* (ROM, saves, injects), *where*
  (another ROM source, an external drive, a network share), *how often* (on change, daily,
  weekly, by hand) and *how many* versions to keep (e.g. the last 10 saves, every save of the last
  30 days).
- Saves are versioned (timestamp, console they came from, checksum); ROMs and discs are only
  copied once and checked by checksum afterwards.
- **From ps5upload** (compared 2026-12-16), for saves: a console's backups in its own folder, so "versions to keep"
  counts per console; a save counts as changed when its time or size differs either way (a wrong
  clock doesn't hide it); a new console isn't backed up before asking, with how many saves and
  how big; a backup waits until the save was left alone for a few minutes; files are written in
  full before they replace the old one; an interrupted backup can be continued.
- A status per game and per rule: backed up, outdated, never; a report of what isn't backed up
  anywhere (e.g. "37 games exist only on gamestation").
- Restoring picks a version and a target (a source folder, a drive, a console over Link).

**ROMs and saves in the game view**
- The game view (M4) gets the tabs **Files** (ROMs, discs, injects with source, size, checksum,
  identification), **Saves** (all versions per console, with date and size; back up, restore,
  export, delete, compare) and **Backups** (which rules cover the game, last run, where the copies
  are).
- From there: set the game's own rule, move a file to another source, mark one copy as the main one.
- Saves come from the consoles (3DS M6, Wii M7, Wii U M8) and from save folders on drives
  and SD cards; until then the tab shows the save files found in the sources.

### M5c · ES-DE as a target (M) – after M5b

[ES-DE](https://es-de.org) (EmulationStation Desktop Edition) is one more device, like a drive:
the app lays out and keeps the ROM folders ES-DE expects, and keeps ES-DE's own data clean (the
maintainer, 2026-11-30). Builds on identified games (M2) and the layouts of M5b.

```mermaid
flowchart LR
  app["Ultimate Game Backup Manager<br/>M2 names, GameTDB, artwork"]
  subgraph esde["ES-DE's folders"]
    roms[("ROM folders<br/>gb, gba, nds, wii, gc …")]
    gl[("gamelists/…/gamelist.xml")]
    media[("downloaded_media/…")]
  end
  scraper["ES-DE's scraper<br/>ScreenScraper account"]
  app -- "lays out: copies, moves, links" --> roms
  app -- "writes what it knows by game ID,<br/>folderlink, nomultiscrape;<br/>removes stale entries" --> gl
  app -- "covers; renames or removes<br/>stale media" --> media
  scraper -- scrapes --> gl
  scraper -- scrapes --> media
  gl -. "shown in the library" .-> app
  media -. "shown in the library" .-> app
```

The `<alternativeEmulator>` block and the fields ES-DE or the user wrote are never touched, and
nothing is written while ES-DE runs.

**Folder structure**
- ES-DE is added in My Consoles with its data folder (`~/ES-DE`); the app reads
  `settings/es_settings.xml` (`ROMDirectory`) and `custom_systems/es_systems.xml` besides
  ES-DE's own `es_systems.xml`, for the systems' folder names (`gb`, `gbc`, `gba`, `nds`, `n64`,
  `nes`, `snes`, `wii`, `gc`, `switch` …) and the file extensions each one accepts.
- It creates the system folders that are missing and puts games into the right one, copied,
  moved or linked (as a task with a preview, M1a/M5b). A system folder that is a symlink to a
  library folder stays one (the maintainer's setup: `ROMDirectory` `~/Games/Retro` with
  `wii` → `~/Games/Wii`, `gc` → `~/Games/GameCube`, `switch` → a Switch folder elsewhere).
- It names what ES-DE would show wrongly: files whose extension the system doesn't accept, Wii
  discs split into `.wbfs` + `.wbf1` (ES-DE must list only the `.wbfs`), macOS leftovers (M5b),
  and games that ES-DE shows by folder and game ID until they are scraped (`Title [ID]/ID.wbfs`)
  – those get their name from M2 written into the gamelist.

**Clean up ES-DE's data**
- The gamelists (`gamelists/<system>/gamelist.xml`): entries for files that are gone are removed,
  paths that moved are corrected (found by checksum or game ID), duplicates merged. The
  `<alternativeEmulator>` block at the top (the emulator chosen per system) and every field ES-DE
  or the user wrote stay as they are.
- The media (`downloaded_media/<system>/<type>/`): files that belong to no game any more are
  listed and removed, files named after an old path are renamed to the new one.
- Like every clean-up in M5b: a list to review first, a log, nothing deleted silently; ES-DE is
  not running while its files are written (the app asks to close it).

**Scraping together, not twice** (the maintainer, 2026-11-30)
- The scraper stays in ES-DE (its ScreenScraper account and all); the app doesn't build one.
- App → ES-DE: what the app already knows by game ID (GameTDB for Wii and GameCube, M2's
  databases and artwork for the rest) is written in ES-DE's format, so ES-DE needn't scrape those
  games: `gamelists/<system>/gamelist.xml` with `name`, `desc`, `releasedate`
  (`YYYYMMDDT000000`), `developer`, `publisher`, `genre`, `players`, `rating` (0.0–1.0), and
  media in `downloaded_media/<system>/<covers|3dboxes|screenshots|titlescreens|marquees|…>/`
  named after the ROM file without its extension. A game in its own folder (`Title [ID]/ID.wbfs`)
  is a `<folder>` entry in ES-DE's gamelist (path `./wbfs/Title [ID]`), its media named after the
  folder (`Title [ID].png`); seen in the maintainer's gamelists. Fields and media ES-DE already
  has are kept, replacing them only after asking; the `<alternativeEmulator>` block is never
  touched.
- ES-DE → app: what ES-DE has scraped (gamelist and media) is shown in the library (M2's covers,
  M4's game view) instead of being downloaded again.
- Written only while ES-DE is closed, as above.

### M1b · Prepare SD cards and drives (M) – after M5b, before M6a

A wizard in My Consoles ("Prepare an SD card or drive") that makes a card or disk ready for a
console: check it, format it if needed – with the tools the operating system brings – and lay out
what the console expects.

```mermaid
flowchart TD
  s1["1 · Choose the target and the disk<br/>external and removable disks only"] --> s2{"2 · MBR, one FAT32 partition,<br/>the right cluster size?"}
  s2 -- yes --> s4
  s2 -- no --> why["Say exactly what is wrong"] --> s3{"3 · Back up the contents<br/>into a ROM source first?"}
  s3 -- yes --> copy["Copy, showing how much"] --> confirm
  s3 -- no --> confirm{"Type the disk's name<br/>to confirm erasing it"}
  confirm -- "disk changed or<br/>name doesn't match" --> stop(["Stop"])
  confirm -- confirmed --> format["Format with the system's own tools:<br/>command shown first, output logged"]
  format --> s4["4 · Lay out the folders of the target,<br/>optional homebrew from official sources"]
  s4 --> done(["Remembered in My Consoles;<br/>the backup copied back if one was made"])
```

**1. Choose the target and the disk**
- Target: Wii SD card, Wii/GameCube USB drive (USB loaders, Nintendont), Wii U SD card, 3DS SD
  card. Wii U game drives are formatted by the Wii U itself (WFS); the wizard only says so.
- Only external and removable disks are offered, never the system disk. Each shows model, size,
  partition scheme, file system and cluster size.

**2. Check what is there**
- Wanted: MBR (not GPT) with one primary FAT32 partition; clusters of 32 KiB up to 32 GiB, 64 KiB
  above (the rule TWBM's drive info already uses). The 3DS wants FAT32 with 64 KiB clusters too.
- If it already fits: no formatting, go on with the layout. If not: say exactly what is wrong
  (e.g. "NTFS: the Wii can't use it, and macOS can only read it").

**3. Back up, then format (only when needed)**
- Before formatting, offer to copy the contents into a ROM source (games, saves, `apps/`) and show
  how much that is.
- Formatting erases everything: the disk's name and size are shown again and must be confirmed by
  typing its name.
- The operating system's own tools do the work; the app builds the command, shows it and runs it
  with the rights it needs:

| OS | Partition + format | Rights |
| --- | --- | --- |
| macOS | `diskutil eraseDisk FAT32 <NAME> MBRFormat /dev/diskN`, then `newfs_msdos -F 32 -c <sectors per cluster> -v <NAME>` on the partition for the cluster size | `diskutil` none; `newfs_msdos` needs administrator rights (password prompt), on the unmounted raw partition `/dev/rdiskNsM`; `-c 128` = 64 KiB clusters (`diskutil` alone picks 32 KiB) |
| Windows | `diskpart` script (`clean`, `convert mbr`, `create partition primary`, `format fs=fat32 unit=<size> quick label=<NAME>`, `assign`) | administrator (UAC prompt) |
| Linux | `parted` (`mklabel msdos`, `mkpart primary fat32`) and `mkfs.fat -F 32 -s <sectors per cluster> -n <NAME>` | `pkexec` |

- Windows refuses FAT32 above 32 GB with its own tools in older versions; newer Windows 11
  versions are said to lift that limit for the command line. To verify; where it doesn't work, the
  wizard explains it instead of falling back to a third-party formatter.

**4. Lay out the card or drive**
- Folders per target: `wbfs/` and `games/` (Wii/GameCube drive), `apps/` (Wii SD), `wiiu/` (Wii U
  SD, Aroma), `3ds/`, `luma/`, `cias/` (3DS SD).
- Optionally the usual homebrew, downloaded at that moment from its official source (Open Shop
  Channel, Universal-DB, the projects' GitHub releases): e.g. USB Loader GX and Nintendont, Aroma,
  Luma3DS's `boot.firm`. Nothing that isn't freely distributable is bundled.
- Then the card or drive is remembered as a device in My Consoles, and the backup (if one was
  made) can be copied back.

**5. Safety**
- The command is shown before it runs, and its output is kept in the app's log.
- A disk that changed between choosing and formatting (unplugged, other disk at the same name) stops
  the wizard.
- Tested first with disk images (`hdiutil` on macOS, loop devices on Linux, VHDs on Windows) in CI,
  never with a real disk.

### M1d · SD cards: manage, back up, set up (M) – after M1b

The SD card of a 3DS, a Wii or a Wii U becomes a device in My Consoles, like a drive: the app
sees what is on it, keeps backups of it and sets up new cards. Builds on M1b (format and layout).

**Recognising a card and its console**
- **From ps5upload** (compared 2026-12-16): a drive the user names is known by its serial number; when none can
  be read, a small hidden ID file at its top, written only on drives the user named. Here also
  for Wii and GameCube drives that mount under changing paths.
- By its content, not its name: 3DS (`Nintendo 3DS/`, `boot.firm`, `luma/`, `3ds/`, `cias/`),
  Wii (`apps/`, `private/wii/`, `wad/`, BootMii's `bootmii/`), Wii U (`wiiu/`,
  `wiiu/environments/aroma/`, `wiiu/apps/`, `wiiu/plugins/`), or a mix (a Wii U card often
  holds vWii homebrew too).
- The card remembers its console (name in My Consoles), so a card in the computer shows up under
  the right console.

**Managing**
- What is on it, grouped: CFW or environment and its version (Luma3DS, Aroma), homebrew apps,
  plugins, CIAs and WADs waiting to be installed, saves, free space; the M1b check of file system
  and cluster size.
- Update homebrew from its official source (Open Shop Channel, Universal-DB, the projects'
  GitHub releases), remove apps, move games and apps between card and library.

**Backing up**
- One backup per card and date in the data folder (or a chosen folder), as a plain copy of the
  files; restoring to the same or to a new, larger card (moving to a bigger card is the common
  case).
- **Irreplaceable files** are marked and their absence warned about, because without them a
  broken console can't be restored:
  - 3DS: the NAND backup and `essential.exefs` from GodMode9 (`gm9/out/`); the content of
    `Nintendo 3DS/` is encrypted for this one console and only works on it.
  - Wii: BootMii's `nand.bin` and `keys.bin`.
  - Wii U: the NAND, `otp.bin` and `seeprom.bin` dumps.
- These files belong to the console and stay on the computer; they are never uploaded or shared.

**Setting up**
- A new card for a console that is already modded: M1b's layout plus the homebrew the console
  uses, or the content of a backup.

**Models and revisions**
- 3DS family: Old 3DS, Old 3DS XL and 2DS take a full-size SD card; New 3DS, New 3DS XL and
  New 2DS XL a microSD card (behind a screwed cover on the New 3DS). The app asks for the model
  once and remembers it with the console.
- Wii: RVL-001 (with GameCube ports), RVL-101 "Family Edition" (no GameCube ports, so no
  Nintendont from discs), RVL-201 Wii mini (**no SD slot**: USB only, so its "card" is a USB
  stick).
- Wii U: one SD slot for Wii U and vWii homebrew; game drives are WFS (see M1b).

### M6a · Softmod wizard (L)

A wizard in My Consoles that takes an unmodded console to custom firmware or the Homebrew Channel,
**following the community guides step by step instead of replacing them**:
[3ds.hacks.guide](https://3ds.hacks.guide), [wii.hacks.guide](https://wii.hacks.guide) and
[wiiu.hacks.guide](https://wiiu.hacks.guide). Order: 3DS first (with M6), then Wii (M7) and Wii U
with vWii (M8).

```mermaid
flowchart TD
  s1["1 · Which console exactly:<br/>model, system version, region"] --> s2{"2 · In the method table?<br/>model × version → guide page"}
  s2 -- no --> start(["Send to the guide's start page,<br/>no guess"])
  s2 -- yes --> step["The guide's steps,<br/>each linking its page"]
  step --- pc["Computer's part, automated:<br/>SD card (M1b, M1d), downloads, checks"]
  step --- cons["Console's part, shown:<br/>done by the user with the guide open"]
  step --> s3{"3 · Backups first: as soon as the<br/>console can make them, copied?"}
  s3 -- "not yet" --> hold["Doesn't go on"] -.-> s3
  s3 -- yes --> s4(["4 · Homebrew and companion app;<br/>the console joins My Consoles"])
```

The state is read back from the SD card, so the wizard can be left and resumed at any step.

**How it works**
- The guides stay the reference: every step names and links its page in the guide; the wizard
  doesn't copy their text (they change, and they are their authors' work). If the guide and the
  wizard disagree, the wizard says to follow the guide.
- The computer's part is automated: preparing the SD card (M1b, M1d), downloading the files a
  step needs from their official sources at that moment, checking that they arrived complete, and
  later reading back what the console wrote (backups).
- The console's part is shown, not done: the wizard says what to do on the console, links the
  guide's page and waits for "done" or reads the result from the card.
- It can be left and resumed: the state is read from the card (e.g. `boot.firm` and `luma/` there:
  boot9strap is installed).
- Nothing that isn't freely distributable is bundled; no keys, no firmware, no piracy tools (the
  guides leave those out too).

**Step 1: which console exactly** – the method depends on model, revision, system version and
region, so the wizard asks first (with pictures and where to read it on the console):
- 3DS: model (Old 3DS / Old 3DS XL / 2DS / **New 3DS / New 3DS XL / New 2DS XL**), system
  version (e.g. `11.17.0-50E`) and region. New models have the faster CPU and the microSD slot;
  some methods work only on New models (super-skaterhax: New 3DS and New 2DS from 11.15.0 to
  11.17.0), others on all models (MSET9).
- Wii: RVL-001, RVL-101 Family Edition or RVL-201 Wii mini; System Menu version and region. The
  guide picks the exploit from that: e.g. str2hax (needs internet, no SD card), Bluebomb
  (Bluetooth; the only way on the Wii mini, which the guide warns is easy to brick).
- Wii U: system version and region; the guide's way to Aroma (e.g. the browser exploit), then
  PayloadLoader for a permanent setup, then vWii through wii.hacks.guide.

**Step 2: the method** – chosen from a table of model × version → guide page, kept as a data file
in the app and checked against the guides before each release. A console that doesn't fit the
table (a newer system version, an unknown revision) gets no guess: the wizard sends the user to the
guide's start page.

**Step 3: backups first** – as soon as the console can make them (GodMode9's NAND backup and
`essential.exefs`, BootMii's NAND backup, the Wii U's NAND, OTP and SEEPROM), the wizard asks for
them and copies them into the console's backups (M1d). It doesn't go on without them.

**Step 4: afterwards** – the usual homebrew (from M1d) and the companion app (vcinject Link on the
3DS, later the Wii and Wii U ones), then the console is added to My Consoles.

**Safety**
- The app never writes to a console's NAND and never runs a step that can brick it; those stay on
  the console, done by the user with the guide open.
- Warnings the guides give (e.g. "don't update", "don't follow video guides for the Wii mini") are
  shown at the step they belong to.
- Tested on real consoles of each model the table names before it is released for that model;
  every test goes into the test log.

### M6 · The rest of the 3DS (M–L)

- Saves: back up and restore.
- HOME Menu: folders and order.
- Universal-DB: homebrew store.
- Injector: build 3DS injects from the library, first through vcinject as a command-line sidecar,
  later ported to Rust.

**From vcinject** – what it does today and this app doesn't (compared 2026-11-10 with vcinject's
`main`, which holds all of its branches; "M1" and "M2" items are listed in those milestones):

- **Status report per console** (`status.py`): Luma3DS, vcinject Link and the installed homebrew
  against their newest releases, the sound firmware `dspfirm.cdc` (RetroArch forwarders need it),
  free space on the SD card; *Update* per finding and *Update all*, including Luma3DS's
  `boot.firm`. The report is mirrored on the 3DS's screen (Link's `report` command, which the
  client has but nothing uses). After updates that need a restart the app restarts the 3DS,
  reconnects and says whether everything worked.
- **Saves** (`saves.py`, `disa.py`): one zip per console and title in the data folder; restore
  picks one. Restoring is untried on hardware in vcinject too.
- **Titles**: save a title's icon and banner; tell official Virtual Console titles and injects
  apart from other games (open in vcinject as well).
- **HOME Menu** (`homemenu.py`): read the layout as on the console, arrange games and apps on the
  SD card and move them into the existing folders; *Save to 3DS* backs up the old layout, writes
  the new one, restarts the 3DS and checks every icon. Folders, system apps and the Game Card
  can't be written while the system runs: vcinject plans a GodMode9 script for that (its
  `docs/TODO.md`); the dead ends it tried are written down there.
- **Homebrew**: besides all of Universal-DB (over 200 apps with a .cia, searchable, with
  screenshots, the version on each 3DS and one button that installs or updates), a short
  *Recommended* list straight from the authors' GitHub releases, only projects with an open
  licence (DSP1, FBI Reloaded, Universal-Updater, Checkpoint, PKSM, ftpd, Anemone3DS), and
  **News**: the latest releases of those, Luma3DS and this app.
- **Injector**, what belongs to it besides building the CIA:
  - Systems: GBA natively (AGB_FIRM; save types detected, 1 Mbit flash), SNES (snes9x), NES
    (VirtuaNES), Game Boy / Color and Mega Drive (RetroArch) as forwarders. Nintendo's own
    GB/GBC emulator is experimental in vcinject (a fresh install lacks `sav.dat`), its NES one
    planned.
  - **VC Console Look**: the 3D banner per console with the game's picture on the cartridge, the
    "Virtual Console" plate in the 13 console languages, the jingle and the VC icon frame
    (`vcbanner.py`, `cgfx.py`); Game Boy looks derived from the GBA one.
  - **Templates** come from titles the user owns, never from the app: a setup checklist that says
    what each system needs, checks it on every start and sets up again what is missing or damaged
    (`health.py`), and export/import of all templates as one private backup (`backup.py`).
    vcinject's idea to read the looks from titles installed on the 3DS over Link is open there too.
  - **Title IDs**: a register of every build so that no ID is used twice (`registry.py`); the
    titles on every console that runs vcinject Link count as taken, and for a 3DS without it its
    `ticket.db` can be imported (`tickets.py`). Rebuilding a game keeps its ID, so the save stays.
  - `makerom` and `bannertool` are needed as long as vcinject is the sidecar; its installers
    bring them along.
  - Per build: title, publisher, release year, own icon and banner, save type, LCD ghosting,
    brightness, plate language; a preview of the HOME Menu icon and the rotating banner.
- **Console pictures**: a photo of the exact model in the colour chosen per console (the 3DS
  can't tell its colour), from Wikimedia Commons, public domain or CC0, downloaded on first use
  (`consolephotos.py`).
- **vcinject Link's source** stays in vcinject (`companion/`, built with devkitARM); this app
  ships the built CIA (#11). Version 13 doesn't have the [Link protocol](LINK_PROTOCOL.md)'s
  streams (commands 19–21) and only answers the discovery query `vcinject?`: a version 14 is
  needed for both, see "Open questions".
- **Views**: the size of the cards changes without steps (slider, Ctrl + mouse wheel), Cover Flow
  next to cards and table.

### M7 · Wii (L)

- Companion app (libogc) speaking the Link protocol: title list, WAD install, saves.
- Drives: FAT32 guidance and formatting help (the WiiGames drive is being reformatted).

### M8 · Wii U (L)

- Companion app for Aroma (`.wuhb`) with WUP installs like WUP Installer GX2, title list, saves.
- Injector modelled on UWUVCI (GPL-3.0, so compatible).

### M9 · Server version in Docker with a web UI (L)

The app as a service on a NAS or home server, in the style of Sonarr/Radarr (the *arr apps):
runs all the time, is used in the browser, watches the collection and does the backup rules on
its own.

```mermaid
flowchart TB
  subgraph core["Core crate, without iced"]
    direction LR
    lib["Library"] ~~~ dev["Devices,<br/>Link client"] ~~~ tasks["Tasks"] ~~~ dbs["Databases"] ~~~ files["File management,<br/>backup rules"]
  end
  desktop["Desktop app<br/>iced"] --> core
  cli["Command line"] --> core
  subgraph docker["Docker image"]
    server["ugbm-server<br/>HTTP API: REST, WebSocket/SSE<br/>web UI, scheduler"]
  end
  server --> core
  browser["Browser"] --> server
  scripts["Scripts, other tools<br/>API key, OpenAPI"] --> server
  volumes[("/config<br/>/data/roms, /data/backups")] --- docker
  server -.-> hooks["Webhooks: Discord,<br/>ntfy, Gotify, e-mail"]
```

- **One core, two faces.** Library, devices, tasks, databases, file management and the Link
  client move into a core crate without iced; the desktop app and the server both use it. This
  split is prepared in every milestone before: new logic goes into the core, not into the UI.
- **Server**: a headless binary (`ugbm-server`) with an HTTP API (REST + WebSocket/SSE for task
  progress and notifications) and the web UI served by the same process. API documented
  (OpenAPI), so scripts and other tools can use it.
- **Web UI** like the *arr apps: sidebar (Library, Missing, Collections, Devices, Tasks,
  Activity/History, Settings, System), tables with filters and bulk actions, a queue page,
  the log and system status (version, disk space, database age, health checks such as "ROM source
  not reachable").
- **Docker image** in the usual home server style:
  - `/config` for settings, databases and the log; ROM sources and backup targets as volumes
    (e.g. `/data/roms`, `/data/backups`), paths mapped in the settings.
  - `PUID`/`PGID`, `TZ`, `UMASK`; port `8765` (to be chosen); multi-arch (amd64, arm64);
    a healthcheck; images on GHCR, built in CI for every tag.
  - A `docker-compose.yml` as an example in the docs.
- **Security**: login (form or basic auth), an API key for scripts, "no login on the local
  network" as an option like the *arr apps; meant for the home network, HTTPS through a reverse
  proxy.
- **From ps5upload** (compared 2026-12-16), for the Docker image: at start the log names every folder the
  container's user can't write, with the `chown` to run; the data folder set by one variable;
  the file picker hides the app's own folder and lists every mounted disk; the web UI can go on a
  phone's home screen and reloads to a new version when idle; optional HTTPS with a self-signed
  certificate whose fingerprint Settings shows; the API's types generated from the Rust types.
- **What changes in a container**:
  - Finding consoles needs UDP broadcast/mDNS: `network_mode: host`, or consoles entered by IP.
  - Formatting disks (M1b) isn't offered; the server works with folders and shares.
  - Keeping the computer awake isn't needed; notifications go to the web UI and optionally to
    webhooks (Discord, ntfy, Gotify, e-mail), as the *arr apps do with "Connect".
- **Scheduler**: backup rules (M5b), database updates (M2) and library scans run on their own,
  with the scan watching the folders for changes.
- Tested in CI with the image started and the API called; a test log entry (see TESTLOG.md) on a
  real NAS before the first release.
- A **command line** on the same core, for scripts without the server: vcinject has one (`build`,
  `verify`, `library`, `doctor`, `3ds install` …), this app none.
- **From ps5upload** (compared 2026-11-14), a working example of this milestone: a Rust engine
  with an HTTP API, a web UI and the same UI as desktop app (Tauri) and as Android and iPhone app,
  a Docker image with a compose file, several devices on one engine at once, 21 languages.

### M10 · PlayStation 5 through ps5upload's helper (L) – later, Nintendo first

The PS5 as one more device (the maintainer, 2026-11-14), not a fork of ps5upload. Looked at on
2026-11-14 in ps5upload at 583cb971 and AVA1 1.0.10; nothing built yet.

**What is there to take over**
- **AVA1** (<https://github.com/phantomptr/ava1>, `ava1` on crates.io, MIT OR Apache-2.0, by
  phantomptr): the protocol every ps5upload transfer uses, a library of its own that doesn't
  depend on ps5upload. Up to 8 parallel lanes, a journal on the receiver so a dropped connection
  or a restart carries on, every file checked with BLAKE3, Noise and ChaCha20-Poly1305, pairing
  with a short code the console shows. The Rust crate is client and node (on tokio); the C
  library (`c/`, 16,000 lines, C11, POSIX threads and sockets, a platform layer of six
  functions) is the node, which runs on the PS5.
- **ps5upload's helper** on the console (its payload, GPL-3.0): the AVA1 node on port 9120 plus
  ps5upload's own methods (`protocol/ps5upload-ava1/app.toml`, `MGMT_METHODS.md`): files, games,
  packages, saves, power. The client's codecs are generated from `app.toml` with `ava1-gen`.
  ps5upload's client (`engine/crates/ps5upload-ava1`, 17,800 lines) leans on its core crate in
  111 places, so it is the reference, not something to copy whole.

```mermaid
flowchart LR
  subgraph pc["Computer: this app"]
    client["ava1 crate as client<br/>on its own tokio runtime"]
    codecs["ps5upload's generated codecs<br/>app_gen.rs from app.toml"]
    elf["ps5upload's helper ELF<br/>from a pinned release"]
  end
  subgraph ps5["PS5, jailbroken"]
    loader["ELF loader<br/>port 9021"]
    helper["ps5upload's helper:<br/>AVA1 node on port 9120,<br/>files, games, packages, saves, power"]
  end
  codecs --- client
  client -- "steps 1–3: pair with the code it shows,<br/>send jobs: lanes, journal, BLAKE3, Noise" --> helper
  elf -- "step 4: stamped with<br/>this app's key" --> loader
  loader -- starts --> helper
```

**Steps, each usable**
1. **Find and pair** (M): the `ava1` crate in the core, on its own tokio runtime next to the
   app's smol; a PS5 that already runs ps5upload's helper (started by ps5upload or an
   autoloader) is added by address in My Consoles, paired with the code it shows, and shows its
   node info. Identity and peers in the data folder, as ps5upload keeps them.
2. **What is on it** (M): ps5upload's generated codecs (`app_gen.rs`, regenerated from its
   `app.toml`) and the few methods needed: volumes and free space, the installed games; shown
   like a console's titles.
3. **Send a game** (M–L): a folder or file as a task with AVA1's `send_job`: resumed after a
   drop, verified, refused when it won't fit. ps5upload's `upload.rs` and `space.rs` as the
   reference.
4. **Start the helper** (M): send ps5upload's helper ELF to the console's ELF loader (port
   9021), stamped with this app's key (AVA1's trust slot), so ps5upload isn't needed at all.
   The helper comes from ps5upload's release, not built here; its version and `app.toml` have
   to match, so the app pins one release and says so.
5. Later: install packages, saves, the library grouping PS5 games with the rest (M4).

**Open**
- **Nobody here has a PS5** (the maintainer, 2026-11-14), so this milestone waits and the
  Nintendo consoles come first. How it is tested when its time comes:
  - Steps 1 and 3 (pairing, sending, resuming after a cut connection, verification) against
    AVA1's own node on the computer (the Rust node of the `ava1` crate, or its C example node
    `examples/c/node.c`), in the tests and by hand; AVA1's `ava1-chaos` proxy cuts and damages
    the connection on purpose.
  - Steps 2 and 4 (ps5upload's methods, starting the helper through the ELF loader) need a real
    jailbroken PS5: built against ps5upload's schema and its test vectors, shipped marked
    "untested on a console", and tried by someone who has one (a test log entry then); listed
    under "Waiting for the Mac" as needing hardware the maintainer doesn't have.
  - Until then only what the Nintendo side needs is taken from ps5upload (the "From ps5upload"
    items of M1a, M1a+, M1c and M2).
- **Keeping up with ps5upload**: what is taken over is checked against ps5upload from time to
  time and its fixes are brought over (the commit it was taken at is noted in the file's header
  and in `third_party/README.md`).
- **ps5upload as a source of ideas, watched** (the maintainer, 2026-12-13): ps5upload releases
  almost daily, so it is looked through again for new features and ideas, not only for fixes
  to the code taken over: every few weeks and at a handover when the last look is older than
  that. What changed since the last comparison (`git log <last commit>..HEAD`, its changelog
  and release notes) is read; what this app could use goes into the milestone it belongs to as
  a "From ps5upload" item with the date, and anything that changes a decision goes to "Open
  questions". Last comparison: 2026-12-16, ps5upload at 79a4740d (13.1.38; the one before:
  2026-11-14 at 583cb971, 12.4.16). Update this line each time.
- `ava1` needs `ring`; whether the Windows XP build (`i686-win7`, "legacy") can have it, or the
  PS5 is left out there.
- ps5upload releases almost daily: how often the pinned helper is moved.
- **Resuming elsewhere**: AVA1 is between two devices on a network, so it doesn't help copies
  to a drive; those get their own resume (compare sizes, verify), as M1a says. For the 3DS the C
  node could replace vcinject Link's own protocol (resume, verification and encryption for
  free), if libctru's threads, sockets and memory carry it – to try with devkitPro, and part of
  the decision about vcinject Link 14.

## Open questions

- How large the database snapshot gets, and whether it needs Git LFS: the No-Intro lists of six
  cartridge consoles are 1.9 MB of text (2026-11-10), the Redump lists of Wii and GameCube
  0.65 MB (2026-11-12), fine without LFS; GameTDB is still to measure.
- How collections are shared between people.
- Whether a source for series exists that is good, open and usable offline (see M5).
- Formatting FAT32 above 32 GB with Windows' own tools: which versions allow it (see M1b).
- Which template syntax for folder layouts, and how undo works when files changed after a run
  (see M5b).
- Where save versions live: next to the game in the ROM source or in one save store (see M5b).
- Web UI: which framework (server-rendered with htmx, or a single-page app), and whether the
  desktop app can also be reached through it (see M9).
- How much of the core can be split from iced without slowing down the milestones before M9.
- Softmod wizard (M6a): the method table per model and system version has to be checked against
  the live guides; the cloud sessions can't reach the guides (network settings), only search
  results about them (2026-10-30). Their pages are linked, not copied; whether short step titles
  may be shown depends on the guides' licence, to check.
- Wii mini (M1d, M6a): the app has to handle a USB stick in place of the SD card.
- **PS5, and ps5upload** (asked 2026-11-14): whether to move to a fork of
  [ps5upload](https://github.com/phantomptr/ps5upload) (Rust engine, Tauri/TypeScript UI, a PS5
  payload; GPL-3.0-or-later, so its code can come here) and bring this app's and vcinject's
  features there, so that one app also does the PS5. Against it for now: ps5upload is very
  large (about 15 MB of Rust, 30 MB of TypeScript) and released almost daily (30 releases in the
  week to 2026-11-13), so a fork falls behind at once or costs a merge every day; this app's UI
  would be rewritten in TypeScript; TinyWiiBackupManager's code is GPL-3.0-only, so it can't go
  upstream. Decided 2026-11-14 (the maintainer): no fork. The PS5 becomes one more device here
  (M10), ps5upload's ideas and code are taken over with credits (marked "From ps5upload" above;
  first #74, RAR and 7z without 7-Zip), and the core is built without iced (M9).
- vcinject Link (M1, M6): where its next version is developed – in vcinject's `companion/` as
  until now, or moved here and renamed for the protocol's `ugbm?` discovery – and whether vcinject
  itself goes on next to this app or only as the injector's sidecar.
