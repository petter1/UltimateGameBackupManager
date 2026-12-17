# 🛠️ Building Ultimate Game Backup Manager

## 🦀 Standard build

**Prerequisites**
- [Rust](https://rust-lang.org/)
- A C compiler

**Steps**
```sh
git clone https://github.com/petter1/UltimateGameBackupManager.git
cd UltimateGameBackupManager
cargo build --release
```

The binary will be at `./target/release/UltimateGameBackupManager`

RAR archives are read by a second small program, `ugbm-unrar`, which the app looks for next to
itself (`cargo build --release --workspace` builds both; the app alone asks an installed 7-Zip).
It is separate because UnRAR's license doesn't fit the app's: see
[LICENSES/UnRAR-exception.md](LICENSES/UnRAR-exception.md).

## 📦 Distribution build

This will be built with linker-plugin-lto for more in-depth optimization. \
Windows builds will be compatible with Windows XP. \
Linux builds can be built on manylinux2014 or newer.

**Prerequisites**
- [just](https://just.systems/)
- [Rust 1.99](https://rust-lang.org/) with the `rust-src` component
- [LLVM 23](https://llvm.org/)
- [NASM](https://www.nasm.us/) (for build-windows-x86)
- [appimagetool](https://github.com/AppImage/appimagetool) (for package-linux-*)
- [node-appdmg](https://github.com/LinusU/node-appdmg) (for package-macos-universal)

For linux builds, dockerfiles with all required tools are provided in `./dockerfiles`).

**Steps**
```sh
git clone https://github.com/petter1/UltimateGameBackupManager.git
cd UltimateGameBackupManager
just build-<os>-<arch>
just package-<os>-<arch>
```

The available os-arch pairs are:
- windows-x64
- windows-arm64
- windows-x86
- linux-x86_64
- linux-aarch64
- linux-i686
- macos-x86_64 (only build)
- macos-arm64 (only build)
- macos-universal (only package)

The binary will be in `./out` \
The distributable artifact will be in `./dist`

### What each package holds

The RAR helper (`ugbm-unrar`) goes next to the app, with `LICENSES` beside it, wherever it can
be built (tried with the release workflow on 2026-12-17; the macOS bundle still waits for a run
on the Mac):

| Target | Download | RAR helper | `LICENSES` |
|---|---|---|---|
| Linux x86_64, aarch64 | AppImage | `usr/bin/ugbm-unrar` | `usr/share/doc/UltimateGameBackupManager/` |
| Linux i686 | AppImage | none: the build image has no 32-bit `libstdc++_nonshared` | the same |
| Windows x64, arm64 | `.exe` alone, and a `.zip` | in the `.zip`, next to the `.exe` | in the `.zip` |
| Windows x86 | `.exe` alone | none: unrar_sys declares UnRAR's `__stdcall` functions `extern "C"` | – |
| macOS universal | DMG | `Contents/MacOS/ugbm-unrar` | `Contents/Resources/LICENSES` |

Where there is no helper, RAR is read through an installed 7-Zip, as before.

```mermaid
flowchart LR
  subgraph build ["just build-os-arch"]
    app["cargo build-dist-…<br/>the app"]
    helper["cargo build-dist-unrar<br/>the helper (64-bit only)"]
  end
  subgraph package ["just package-os-arch"]
    appimage["AppImage:<br/>usr/bin, usr/share/doc"]
    zip["Windows: .exe,<br/>and .zip with the helper"]
    dmg["macOS: lipo both<br/>architectures, sign, DMG"]
  end
  app --> appimage
  app --> zip
  app --> dmg
  helper -- "if built" --> appimage
  helper --> zip
  helper --> dmg
  licenses[("LICENSES")] --> appimage
  licenses --> zip
  licenses --> dmg
```

The C++ of UnRAR needs a few flags in `.cargo/dist.toml`: `-stdlib=libstdc++` on Linux (unrar_sys
asks clang for libc++), and for clang-cl on Windows `/EHsc` (UnRAR throws exceptions) and `-maes
-mssse3` on x64 (its AES and SSSE3 code checks the CPU at run time but marks its functions for GCC
only).

## 🗜️ How the app reads archives

The app reads 7z itself (`sevenz-rust2`, LZMA and LZMA2) and RAR through the helper, a separate
program because UnRAR's license doesn't fit the app's
([LICENSES/UnRAR-exception.md](LICENSES/UnRAR-exception.md)). Both are taken over from
[ps5upload](https://github.com/phantomptr/ps5upload). When they can't read an archive, an
installed 7-Zip is asked (`src/library/archives.rs`).

```mermaid
flowchart TD
  ask["archives::list or archives::read"] --> ext{"Extension"}
  ext -- ".7z" --> sevenz["src/library/sevenz.rs:<br/>in the app"]
  ext -- ".rar" --> find{"The helper:<br/>UGBM_UNRAR_BIN,<br/>else next to the app"}
  find --> rar["src/library/rar.rs starts it<br/>and talks over its pipes"]
  sevenz -- "fails: other methods,<br/>damaged" --> seven
  rar -- "missing, blocked by Windows,<br/>or fails" --> seven["7-Zip on the computer:<br/>7zz, 7z or 7za<br/>(src/library/sevenzip.rs)"]
  seven -- "none either" --> none["The archive stays unread"]
```

The helper is started for every RAR operation and speaks a small protocol on stdin and stdout
(described in `crates/ugbm-unrar/src/main.rs`): one JSON request line, then frames of a tag byte,
a length and the payload. The password, if any, travels only in the request line.

```mermaid
sequenceDiagram
  participant App as App (src/library/rar.rs)
  participant Helper as ugbm-unrar

  App->>Helper: request line: op list or walk, path, password
  Helper-->>App: O, the archive opened (solid or not)
  alt list
    loop every entry
      Helper-->>App: H, the entry's header (name, size, time …)
    end
    Helper-->>App: Z, the end
  else walk
    loop every entry
      Helper-->>App: H, the entry's header
      App->>Helper: S skip it, R read it, or C count its bytes
      Helper-->>App: D frames of at most 1 MiB (R), or N sizes (C)
      Helper-->>App: E, the entry is done
    end
    Helper-->>App: Z, the end
  end
  Note over App,Helper: X ends it at any point with UnRAR's error,<br/>the app stops a walk early by ending the helper
```


## Icons

All icons are made from `assets/icon.svg`. After changing it, run `just icons` (needs
[resvg](https://github.com/linebender/resvg) – `cargo install resvg` – and ImageMagick). It writes
the PNGs, `package/windows/icon.ico`, the window icon, the Linux AppDir sizes and the macOS iconset;
the `.icns` is only made on macOS, where `iconutil` exists. The generated files are committed.

A newer ImageMagick may write `icon.ico` with different bytes but the same pixels (the 256 px
layer as BMP instead of PNG, about 300 KB instead of 46 KB); keep the committed one then.

## Trying a build on macOS

`cargo run` starts the bare binary: the Dock shows a generic icon, and system notifications and
the `.app`'s name can't be checked. For those, put the binary into a copy of the bundle:

```sh
rm -rf /tmp/ugbm && mkdir /tmp/ugbm
cp -R package/macos/App /tmp/ugbm/UltimateGameBackupManager.app
mkdir -p /tmp/ugbm/UltimateGameBackupManager.app/Contents/MacOS
cargo build
cp target/debug/UltimateGameBackupManager /tmp/ugbm/UltimateGameBackupManager.app/Contents/MacOS/
codesign --force --deep -s - /tmp/ugbm/UltimateGameBackupManager.app
open /tmp/ugbm/UltimateGameBackupManager.app
```

Things to know:

- **Every rebuild is a new app for macOS.** The ad-hoc signature (its cdhash) changes with the
  binary, so macOS asks again for access to removable volumes (and other folders). Until that
  prompt is answered, reading the drive waits. Started from a terminal instead
  (`/tmp/ugbm/UltimateGameBackupManager.app/Contents/MacOS/UltimateGameBackupManager`), the app
  has the terminal's permissions and nothing is asked.
- The app uses the real data folder (`~/Library/Application Support/io.github.petter1.UltimateGameBackupManager`),
  so a test build sees the real library, drives and consoles, and writes to them.
- Whether the computer is kept awake: `pmset -g assertions` while a task runs. Other apps
  (Amphetamine, an open Claude or Electron app) may hold the same assertion, so a "Mac left alone
  until it would sleep" test needs them closed.
