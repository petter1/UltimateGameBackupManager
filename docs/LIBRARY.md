# How the library is scanned

The library (M2) shows every game in the ROM sources set in the settings: folders on this
computer, a NAS or an external drive. This page follows a scan from the start of the app to the
pictures in the window, as `main` has it on 2026-12-17. How an item gets its name, and how the
game databases stay current, are drawn in the roadmap ([M2](ROADMAP.md#m2--game-databases-m)).

## From the start of the app to the window

The app shows the last scan at once and scans again behind it. Each source is scanned on its own
thread, so a source that doesn't answer (a NAS asleep, a drive gone) holds up only itself: after
15 seconds without reading anything (`SOURCE_SILENCE` in `src/library.rs`) its items come from the
last scan, and a warning names it.

```mermaid
sequenceDiagram
  participant App as App (src/update.rs)
  participant Data as Data folder
  participant Scan as scan_async (src/library.rs)
  participant Source as One thread per ROM source
  participant Art as Box art (src/library/artwork.rs)

  App->>Data: load_cache: library.json
  Data-->>App: the last scan, shown at once
  App->>Scan: ScanLibrary
  Scan->>Data: library-checksums.json, library-archives.json
  par every source at once
    Scan->>Source: scan_source: walk, then read_item for each find
    Source-->>Scan: items and checksums
  and a source silent for 15 s
    Scan->>Data: its items from library.json
    Scan-->>App: warning, "doesn't answer"
  end
  Scan->>Data: write the checksums and what the archives hold
  Scan-->>App: GotLibrary: all items, sorted, copies merged
  App->>App: reidentify with the game databases as they are now
  App->>Data: save_cache: library.json
  App->>Art: load the box art the items lack
  Art-->>App: GotBoxart, one picture at a time
```

The databases can be refreshed while a scan runs (once a day, `src/romdb/update.rs`): the app
then identifies the items again with `reidentify`, without scanning, and loads the box art newly
known games have.

## Walking a source

`walk` goes through the folders, at most 8 deep (`MAX_DEPTH`). Hidden files and folders (a name
starting with a dot) are left out. A folder can be one item as a whole; otherwise the files in it
are sorted by their extension (`classify`).

```mermaid
flowchart TD
  entry["An entry in a folder"] --> hidden{"Name starts<br/>with a dot?"}
  hidden -- yes --> skip["Left out"]
  hidden -- no --> type{"Folder or file?"}

  type -- folder --> release{"One release in RAR parts<br/>(.r00 … or .partNN.rar,<br/>maybe .sfv, .nfo),<br/>not a platform folder?"}
  release -- yes --> archive["One item: a release folder<br/>(kind Archive)"]
  release -- no --> sd{"A copy of an SD card<br/>(a Nintendo 3DS folder,<br/>or apps next to wiiu …)?"}
  sd -- yes --> backup["One item: an SD card backup"]
  sd -- no --> deep{"Less than 8 deep?"}
  deep -- yes --> walkin["Walk into it"]
  deep -- no --> skip

  type -- file --> classify{"classify:<br/>extension and folders above"}
  classify -- "known" --> found["A find: path, platform, kind<br/>(ROM, disc, CIA, WAD, Wii U title, archive)"]
  classify -- "unknown" --> skip
```

## Reading what was found

`read_item` makes a library item out of each find. Reading a file is the slow part, so whatever
was read is noted in the data folder with the file's size and time of its last change, and read
again only when one of them changes.

```mermaid
flowchart TD
  find["A find"] --> kind{"Kind"}

  kind -- "ROM" --> known{"In library-checksums.json<br/>with the same size and time?"}
  known -- yes --> ids["SHA-1, CRC32, serial"]
  known -- no --> hash["Read the file once and hash it<br/>(a zip under a ROM's name: the ROM in it)"] --> ids
  ids --> nointro["romdb::identify: the No-Intro list<br/>of its platform"]

  kind -- "zip" --> onezip{"One ROM in it?"}
  onezip -- yes --> known
  onezip -- no --> plain["An archive item, named by the file"]

  kind -- "RAR or 7z" --> peeked{"In library-archives.json<br/>with the same size and time?"}
  peeked -- no --> seven["Listed by 7-Zip<br/>(src/library/sevenzip.rs)"] --> onerar
  peeked -- yes --> onerar{"One ROM in it?"}
  onerar -- yes --> known
  onerar -- no --> plain

  kind -- "CIA" --> smdh["Title ID, name and icon<br/>from the SMDH"]
  kind -- "Wii or GameCube disc" --> header["Game ID from the disc header,<br/>GameTDB's name (twbm_idmap)"]
  kind -- "Wii U title" --> wiiu["Product code: GameTDB's name;<br/>bare title ID: a folder above,<br/>or meta.xml in an archive nearby"]

  header --> redump["identify_disc: the Redump name<br/>for the game ID"]
  plain --> redump
```

RAR and 7z need a 7-Zip on the computer (`7zz`, `7z` or `7za`) on `main`; pull request #74 reads
them without it: 7z in the app, RAR through its own helper program (see
[BUILDING.md](../BUILDING.md) on that branch).

## After the scan

- **Copies**: the same ROM data, zipped or not, or the same file name and size in several places
  is one item with copies (`merge_copies`); the copy on this computer leads over one that is
  only in the cloud.
- **Order**: by platform, then by title.
- **Box art**: for every identified ROM, libretro's thumbnail of its release
  (`src/library/artwork.rs`), kept as JPEG in `covers/libretro/` and turned into a box seen at
  an angle (`src/library/box3d.rs`). A picture the server doesn't have is noted and not asked
  for again for a month.

## What the data folder holds

| File | What is in it | Written |
|---|---|---|
| `library.json` | the last scan's items | after every scan and database update |
| `library-checksums.json` | each ROM's path, size, time of last change, CRC32, SHA-1, serial | after every scan |
| `library-archives.json` | what each RAR and 7z holds, with its size and time | after every scan |
| `databases/` | the No-Intro, Redump and GameTDB lists as refreshed at run time, with each DAT's line numbers | by the daily check |
| `covers/libretro/` | box art, one JPEG per release, and the notes of missing ones | when a picture is loaded |

A source that didn't answer keeps its checksums and archive contents from the scan before, so
nothing has to be read again once it is back.
