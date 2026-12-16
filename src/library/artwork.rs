// SPDX-FileCopyrightText: 2026 Yanik Fuchs <yanik.fuchs@me.com>
// SPDX-License-Identifier: GPL-3.0-only

//! Box art, title screens and logos of the ROMs the game databases know, from libretro's
//! thumbnail server (`thumbnails.libretro.com/<list>/Named_Boxarts/<release>.png`, likewise
//! `Named_Titles` and `Named_Logos`), found by the release's name. Each picture is downloaded
//! once and kept in `covers/libretro/` in the data folder: a box art made smaller as a JPEG,
//! title screens and logos as PNGs; a release the server has no picture of is asked for again
//! after a month. The library shows the box art turned as a box seen at an angle, like the Wii
//! and GameCube covers; the game info shows the title screen and the logo too.
//!
//! Wii and GameCube discs show the same cover as the drive's games: GameTDB's `cover3D` by
//! game ID, kept in the data folder's `covers/` ([`covers`]), so a game on the drive and in the
//! library loads its cover once.

use super::{ItemId, LibraryItem, Platform, box3d};
use crate::{
    config::PreferredLanguage,
    games::covers::{self, CoverType},
    romdb::{self, Match},
    util::http,
};
use anyhow::{Result, bail};
use iced::widget;
use image::{ImageFormat, codecs::jpeg::JpegEncoder, imageops::FilterType};
use smol::stream::{self, Stream, StreamExt};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use wii_disc_info::game_id::GameID;

const THUMBNAILS: &str = "https://thumbnails.libretro.com/";

/// A kind of picture on the thumbnail server (it also has `Named_Snaps`, pictures of play)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Thumbnail {
    /// the box, shown in the lists and the game info
    Boxart,
    /// the title screen, shown in the game info
    Title,
    /// the game's logo (mostly with a transparent background), shown in the game info
    Logo,
}

impl Thumbnail {
    /// Its folder on the server and in the data folder
    fn folder(self) -> &'static str {
        match self {
            Self::Boxart => "Named_Boxarts",
            Self::Title => "Named_Titles",
            Self::Logo => "Named_Logos",
        }
    }

    /// How it is kept: a box art is a photo, which a PNG of 256 pixels keeps in about 120 KB, a
    /// JPEG in about 20; a title screen is pixels that a JPEG would blur, a logo needs its
    /// transparency
    fn extension(self) -> &'static str {
        match self {
            Self::Boxart => "jpg",
            Self::Title | Self::Logo => "png",
        }
    }

    /// The longer side of a kept picture, in pixels: the server's are up to about 1000; the
    /// library shows box art at 48, the game info at 200, a title screen at 144 (they are
    /// 160 × 144 to 256 × 224 as the consoles drew them), a logo at 60
    fn kept_size(self) -> u32 {
        match self {
            Self::Boxart => 256,
            Self::Title | Self::Logo => 512,
        }
    }
}

/// The quality a kept picture is saved with
const JPEG_QUALITY: u8 = 85;

/// A download larger than this isn't a box art
const MAX_DOWNLOAD: usize = 16 * 1024 * 1024;

/// How long a missing picture isn't asked for again
const ASK_AGAIN_AFTER: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// The release's name as the thumbnail server has it: the DAT's escaped quotes undone, and
/// `&*/:`<>?\|"` replaced by `_`, as libretro's frontends do
fn file_name(release: &str) -> String {
    release
        .replace("\\\"", "\"")
        .chars()
        .map(|c| if "&*/:`<>?\\|\"".contains(c) { '_' } else { c })
        .collect()
}

/// `text` for a URL path: everything but letters, digits and `-._~` percent-encoded
fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// A picture of a release on the thumbnail server; `platform` is its list's
fn thumbnail_url(kind: Thumbnail, platform: Platform, release: &str) -> Option<String> {
    let list = romdb::list_name(platform)?;
    Some(format!(
        "{THUMBNAILS}{}/{}/{}.png",
        encode(list),
        kind.folder(),
        encode(&file_name(release))
    ))
}

/// Where a picture of a release is kept in the data folder
pub fn thumbnail_path(
    data_dir: &Path,
    kind: Thumbnail,
    platform: Platform,
    release: &str,
) -> Option<PathBuf> {
    let list = romdb::list_name(platform)?;
    Some(
        data_dir
            .join("covers/libretro")
            .join(list)
            .join(kind.folder())
            .join(format!("{}.{}", file_name(release), kind.extension())),
    )
}

/// The file that says the server had no box art of a release, next to where it would be kept
fn missing_marker(path: &Path) -> PathBuf {
    path.with_added_extension("missing")
}

/// What became of asking for a picture
#[derive(Debug, PartialEq, Eq)]
pub enum Fetched {
    /// kept at this path (also when it was there already)
    Kept(PathBuf),
    /// the server has none (or had none less than a month ago)
    Missing,
}

/// A picture of a release: the one kept, else downloaded from the thumbnail server and kept;
/// blocking. An error when the server doesn't answer (no network): nothing is noted then.
///
/// The server's names lag behind the lists' ("Metroid - Zero Mission (USA)" for today's "(USA,
/// Australia)"), so when it has no picture by the release's name, the one of the same game in
/// its folder's listing is taken ([`closest`]).
pub fn fetch_thumbnail(
    data_dir: &Path,
    kind: Thumbnail,
    platform: Platform,
    release: &str,
) -> Result<Fetched> {
    let (Some(path), Some(url), Some(list)) = (
        thumbnail_path(data_dir, kind, platform, release),
        thumbnail_url(kind, platform, release),
        romdb::list_name(platform),
    ) else {
        return Ok(Fetched::Missing);
    };
    let other = || {
        let names = listing(data_dir, list, kind)?;
        Ok(closest(&file_name(release), &names).map(|name| {
            format!(
                "{THUMBNAILS}{}/{}/{}.png",
                encode(list),
                kind.folder(),
                encode(name)
            )
        }))
    };
    fetch(&path, &url, kind, other, |url| {
        http::get_bytes(url, MAX_DOWNLOAD)
    })
}

/// The names of the pictures of a kind in a list's folder on the server (without `.png`), from
/// its listing (an HTML page of about 2 MB), kept for a month next to the list's pictures
fn listing(data_dir: &Path, list: &str, kind: Thumbnail) -> Result<Vec<String>> {
    let kept = data_dir
        .join("covers/libretro")
        .join(list)
        .join(format!("{}.txt", kind.folder()));
    let fresh = fs::metadata(&kept)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < ASK_AGAIN_AFTER);
    if fresh && let Ok(text) = fs::read_to_string(&kept) {
        return Ok(text.lines().map(str::to_string).collect());
    }

    // a list's folder is never empty: without it (as during an outage of the server on
    // 2026-11-30, when every folder answered 404) nothing is noted as missing, so the next scan
    // asks again
    let url = format!("{THUMBNAILS}{}/{}/", encode(list), kind.folder());
    let Some(page) = http::get_bytes(&url, MAX_DOWNLOAD)? else {
        bail!("the thumbnail server has no folder {url}");
    };
    let names = names_in_listing(&String::from_utf8_lossy(&page));
    if names.is_empty() {
        bail!("the thumbnail server lists nothing in {url}");
    }
    if let Some(folder) = kept.parent() {
        fs::create_dir_all(folder)?;
        fs::write(&kept, names.join("\n"))?;
    }
    Ok(names)
}

/// The `.png` files a server's listing links to, by name
fn names_in_listing(page: &str) -> Vec<String> {
    page.split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"'))
        .filter_map(|(link, _)| link.strip_suffix(".png"))
        .filter(|link| !link.contains('/'))
        .map(decode)
        .collect()
}

/// `%XX` in a URL undone
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = text
                .get(i + 1..i + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A game's title without its tags, only letters and digits, lower case: "Mega Man - Battle
/// Network 4 - Red Sun (USA)" and "Mega Man Battle Network 4 - Red Sun (USA)" are the same
fn title_key(name: &str) -> String {
    let title = name.split(" (").next().unwrap_or(name);
    title
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The tags of a name, in brackets: "(USA, Australia) (Rev 1)" gives "USA", "Australia", "Rev 1"
fn tags(name: &str) -> Vec<&str> {
    name.split(['(', '['])
        .skip(1)
        .filter_map(|part| part.split_once([')', ']']).map(|(tag, _)| tag))
        .flat_map(|tag| tag.split(", "))
        .collect()
}

/// Of `names`, the box art of the same game as `wanted` (a release's file name) that fits best:
/// the same title, then the most tags in common (region, languages), not a re-release or
/// unfinished one, then the shortest name
fn closest<'a>(wanted: &str, names: &'a [String]) -> Option<&'a str> {
    const UNLIKE: [&str; 6] = [
        "Virtual Console",
        "Beta",
        "Proto",
        "Demo",
        "Sample",
        "Switch Online",
    ];
    let key = title_key(wanted);
    let wanted_tags = tags(wanted);
    names
        .iter()
        .filter(|name| title_key(name) == key && name.as_str() != wanted)
        .min_by_key(|name| {
            let tags = tags(name);
            let unlike = tags
                .iter()
                .filter(|t| UNLIKE.iter().any(|u| t.starts_with(u)))
                .count();
            let common = tags.iter().filter(|t| wanted_tags.contains(t)).count();
            (unlike, std::cmp::Reverse(common), name.len())
        })
        .map(String::as_str)
}

fn fetch(
    path: &Path,
    url: &str,
    kind: Thumbnail,
    other: impl FnOnce() -> Result<Option<String>>,
    get: impl Fn(&str) -> Result<Option<Vec<u8>>>,
) -> Result<Fetched> {
    if path.is_file() {
        return Ok(Fetched::Kept(path.to_path_buf()));
    }
    let marker = missing_marker(path);
    if asked_lately(&marker) {
        return Ok(Fetched::Missing);
    }

    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)?;
    let data = match get(url)? {
        Some(data) => data,
        None => match other()?.map(|url| get(&url)).transpose()?.flatten() {
            Some(data) => data,
            None => {
                fs::write(&marker, b"")?;
                return Ok(Fetched::Missing);
            }
        },
    };
    let Ok(picture) = image::load_from_memory_with_format(&data, ImageFormat::Png) else {
        bail!("{url} isn't a PNG");
    };
    let size = kind.kept_size();
    let larger = picture.width().max(picture.height()) > size;
    let kept = match kind {
        Thumbnail::Boxart => {
            let picture = if larger {
                picture.resize(size, size, FilterType::Triangle)
            } else {
                picture
            };
            let mut jpeg = Vec::new();
            JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
                .encode_image(&picture.to_rgb8())?;
            jpeg
        }
        // as the server has it, unless it is larger than shown
        Thumbnail::Title | Thumbnail::Logo if !larger => data,
        Thumbnail::Title | Thumbnail::Logo => {
            let mut png = Vec::new();
            picture
                .resize(size, size, FilterType::Triangle)
                .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)?;
            png
        }
    };

    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(&kept)?;
    file.persist(path)?;
    let _ = fs::remove_file(&marker);
    Ok(Fetched::Kept(path.to_path_buf()))
}

/// What an item's picture is of
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Art {
    /// a release the game databases know: its box art from libretro
    Release(Platform, String),
    /// a Wii or GameCube disc: its cover from GameTDB by its game ID, the one the drive's games
    /// show
    Disc(GameID),
}

/// What an item shows a picture of: a ROM the databases know by its checksum (by its serial only
/// the game is known, not the release), or a Wii or GameCube disc whose game ID was read
fn art_of(item: &LibraryItem) -> Option<Art> {
    if matches!(item.platform, Platform::Wii | Platform::GameCube)
        && let Some(ItemId::Game(id)) = &item.id
    {
        return id.parse().ok().map(Art::Disc);
    }
    let found = item.rom.as_ref()?.identified.as_ref()?;
    (found.how != Match::Serial).then(|| Art::Release(found.platform, found.release.clone()))
}

/// The release whose box art, title screen and logo an item shows, when the databases know it by
/// its checksum
pub fn release_of(item: &LibraryItem) -> Option<(Platform, String)> {
    match art_of(item)? {
        Art::Release(platform, release) => Some((platform, release)),
        Art::Disc(_) => None,
    }
}

/// The title screen and logo of a release, for the game info
#[derive(Debug, Clone, Default)]
pub struct Extras {
    pub title: Option<widget::image::Handle>,
    pub logo: Option<widget::image::Handle>,
}

/// The title screen and logo of a release: kept, else downloaded and kept; blocking. One the
/// server doesn't have, or can't send (no network), is left out.
pub fn extras(data_dir: &Path, platform: Platform, release: &str) -> Extras {
    let one = |kind: Thumbnail| match fetch_thumbnail(data_dir, kind, platform, release) {
        Ok(Fetched::Kept(path)) => fs::read(path).ok().map(widget::image::Handle::from_bytes),
        Ok(Fetched::Missing) => None,
        Err(e) => {
            eprintln!("WARNING: {}: {e:#}", kind.folder());
            None
        }
    };
    Extras {
        title: one(Thumbnail::Title),
        logo: one(Thumbnail::Logo),
    }
}

/// Whether the picture of `art` is kept in the data folder
fn is_kept(data_dir: &Path, art: &Art) -> bool {
    match art {
        Art::Release(platform, release) => {
            thumbnail_path(data_dir, Thumbnail::Boxart, *platform, release)
                .is_some_and(|path| path.is_file())
        }
        Art::Disc(id) => covers::cover_path(&data_dir.join("covers"), *id).is_file(),
    }
}

/// Gives the items of a newer scan the picture the older items show, so it isn't loaded again
pub fn carry_over(old: &[LibraryItem], new: &mut [LibraryItem]) {
    let shown: HashMap<Art, &widget::image::Handle> = old
        .iter()
        .filter_map(|item| Some((art_of(item)?, item.icon.as_ref()?)))
        .collect();
    for item in new.iter_mut().filter(|item| item.icon.is_none()) {
        if let Some(handle) = art_of(item).and_then(|art| shown.get(&art)) {
            item.icon = Some((*handle).clone());
        }
    }
}

/// Shows a picture on every item of what it is of
pub fn show(items: &mut [LibraryItem], art: &Art, handle: &widget::image::Handle) {
    for item in items.iter_mut() {
        if item.icon.is_none() && art_of(item).as_ref() == Some(art) {
            item.icon = Some(handle.clone());
        }
    }
}

/// What the items that show no picture yet are of, each once; those kept in the data folder
/// first, so that they are shown also when the server can't be reached
pub fn wanted(data_dir: &Path, items: &[LibraryItem]) -> Vec<Art> {
    let wanted: BTreeSet<Art> = items
        .iter()
        .filter(|item| item.icon.is_none())
        .filter_map(art_of)
        .collect();
    let (kept, other): (Vec<_>, Vec<_>) =
        wanted.into_iter().partition(|art| is_kept(data_dir, art));
    kept.into_iter().chain(other).collect()
}

/// The cover of a Wii or GameCube disc: the one kept (also by the drive's games), else
/// downloaded from GameTDB, in its region's language or else in English, and kept as GameTDB has
/// it; blocking. As with box art, a cover GameTDB doesn't have is asked for again after a month,
/// and an error means the server doesn't answer.
pub fn fetch_disc_cover(
    data_dir: &Path,
    id: GameID,
    preferred_language: PreferredLanguage,
) -> Result<Fetched> {
    let path = covers::cover_path(&data_dir.join("covers"), id);
    let (url, english) = covers::cover_urls(id, CoverType::Cover3D, preferred_language);
    fetch_as_is(&path, &url, english, |url| {
        http::get_bytes(url, MAX_DOWNLOAD)
    })
}

/// [`fetch`] for a picture kept as the server has it (a PNG), with one other URL to try
fn fetch_as_is(
    path: &Path,
    url: &str,
    other: Option<String>,
    get: impl Fn(&str) -> Result<Option<Vec<u8>>>,
) -> Result<Fetched> {
    if path.is_file() {
        return Ok(Fetched::Kept(path.to_path_buf()));
    }
    let marker = missing_marker(path);
    if asked_lately(&marker) {
        return Ok(Fetched::Missing);
    }
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)?;
    let data = match get(url)? {
        Some(data) => data,
        None => match other.map(|url| get(&url)).transpose()?.flatten() {
            Some(data) => data,
            None => {
                fs::write(&marker, b"")?;
                return Ok(Fetched::Missing);
            }
        },
    };
    if image::guess_format(&data).ok() != Some(ImageFormat::Png) {
        bail!("{url} isn't a PNG");
    }
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(&data)?;
    file.persist(path)?;
    let _ = fs::remove_file(&marker);
    Ok(Fetched::Kept(path.to_path_buf()))
}

/// Whether the server was asked for a picture it didn't have less than a month ago
fn asked_lately(marker: &Path) -> bool {
    fs::metadata(marker)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < ASK_AGAIN_AFTER)
}

/// A kept box art turned into a box seen at an angle ([`box3d`]), ready to be shown
fn turned(path: &Path) -> Result<widget::image::Handle> {
    let turned = box3d::render(&image::open(path)?.to_rgb8());
    Ok(widget::image::Handle::from_rgba(
        turned.width(),
        turned.height(),
        turned.into_raw(),
    ))
}

/// Loads the pictures of `wanted` one after the other, downloading what isn't kept yet: a box art
/// turned as a box, a disc's cover as GameTDB has it (seen at an angle already). The discs'
/// covers first, then the box art; each server is left at the first time it doesn't answer (no
/// network, or an outage), so the next scan tries again, while the other goes on.
pub fn load(
    data_dir: &'static Path,
    wanted: Vec<Art>,
    preferred_language: PreferredLanguage,
) -> impl Stream<Item = (Art, widget::image::Handle)> {
    let (discs, releases): (Vec<_>, Vec<_>) = wanted
        .into_iter()
        .partition(|art| matches!(art, Art::Disc(_)));
    let from = |wanted: Vec<Art>| {
        stream::iter(wanted)
            .then(move |art| async move {
                let shown = smol::unblock({
                    let art = art.clone();
                    move || picture(data_dir, &art, preferred_language)
                })
                .await;
                (art, shown)
            })
            .take_while(|(_, shown)| {
                if let Err(e) = shown {
                    eprintln!("WARNING: box art: {e:#}");
                }
                shown.is_ok()
            })
            .filter_map(|(art, shown)| Some((art, shown.ok()??)))
    };
    from(discs).chain(from(releases))
}

/// The picture of `art`, ready to be shown; downloaded when it isn't kept yet; blocking
fn picture(
    data_dir: &Path,
    art: &Art,
    preferred_language: PreferredLanguage,
) -> Result<Option<widget::image::Handle>> {
    match art {
        Art::Release(platform, release) => {
            match fetch_thumbnail(data_dir, Thumbnail::Boxart, *platform, release)? {
                Fetched::Kept(path) => turned(&path).map(Some),
                Fetched::Missing => Ok(None),
            }
        }
        Art::Disc(id) => match fetch_disc_cover(data_dir, *id, preferred_language)? {
            Fetched::Kept(path) => Ok(Some(widget::image::Handle::from_bytes(fs::read(path)?))),
            Fetched::Missing => Ok(None),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::cell::Cell;

    #[test]
    fn a_release_s_box_art_is_found_by_its_name() {
        assert_eq!(
            thumbnail_url(
                Thumbnail::Boxart,
                Platform::GameBoyAdvance,
                "Metroid Fusion (USA)"
            )
            .as_deref(),
            Some(
                "https://thumbnails.libretro.com/Nintendo%20-%20Game%20Boy%20Advance/\
                 Named_Boxarts/Metroid%20Fusion%20%28USA%29.png"
            )
        );
        // characters a file name can't have become "_", the DAT's escaped quotes too
        assert_eq!(
            file_name("Zeta: \\\"Quest\\\" & More? (USA)"),
            "Zeta_ _Quest_ _ More_ (USA)"
        );
        assert_eq!(thumbnail_url(Thumbnail::Boxart, Platform::WiiU, "x"), None);

        // title screens and logos are in their own folders, and kept as PNGs
        assert_eq!(
            thumbnail_url(Thumbnail::Logo, Platform::GameBoy, "Tetris (World)").as_deref(),
            Some(
                "https://thumbnails.libretro.com/Nintendo%20-%20Game%20Boy/\
                 Named_Logos/Tetris%20%28World%29.png"
            )
        );
        let dir = Path::new("data");
        assert_eq!(
            thumbnail_path(dir, Thumbnail::Title, Platform::GameBoy, "Tetris (World)"),
            Some(dir.join("covers/libretro/Nintendo - Game Boy/Named_Titles/Tetris (World).png"))
        );
    }

    fn no_other() -> Result<Option<String>> {
        Ok(None)
    }

    #[test]
    fn a_box_art_of_the_same_game_is_found_under_another_name() {
        let names: Vec<String> = [
            "Metroid - Zero Mission (Europe) (En,Fr,De,Es,It)",
            "Metroid - Zero Mission (USA)",
            "Metroid - Zero Mission (USA) (Virtual Console)",
            "Metroid Fusion (USA)",
            "Mega Man Battle Network 4 - Red Sun (USA)",
            "Mega Man Battle Network 4 - Blue Moon (USA)",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            closest("Metroid - Zero Mission (USA, Australia)", &names),
            Some("Metroid - Zero Mission (USA)")
        );
        assert_eq!(
            closest("Mega Man - Battle Network 4 - Red Sun (USA)", &names),
            Some("Mega Man Battle Network 4 - Red Sun (USA)")
        );
        assert_eq!(closest("Metroid - Other M (USA)", &names), None);

        let page = r#"<a href="../">..</a><a href="Mega%20Man%20(USA,%20Europe).png">x</a>
                      <a href="sub/">sub</a><a href="Zeta%20%26%20Co%20(Japan).png">y</a>"#;
        assert_eq!(
            names_in_listing(page),
            ["Mega Man (USA, Europe)", "Zeta & Co (Japan)"]
        );
    }

    #[test]
    fn another_name_is_asked_for_when_the_release_s_isn_t_there() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Named_Boxarts/Game (USA, Australia).jpg");
        let get = |url: &str| Ok((url == "other").then(|| png(4, 4)));
        let other = || Ok(Some("other".to_string()));
        assert_eq!(
            fetch(&path, "exact", Thumbnail::Boxart, other, get).unwrap(),
            Fetched::Kept(path.clone())
        );

        // neither there: noted as missing
        let path = dir.path().join("Named_Boxarts/Nothing (USA).jpg");
        let other = || Ok(Some("gone".to_string()));
        assert_eq!(
            fetch(&path, "exact", Thumbnail::Boxart, other, get).unwrap(),
            Fetched::Missing
        );
        assert!(missing_marker(&path).exists());
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let picture = RgbaImage::from_pixel(width, height, Rgba([200, 30, 30, 255]));
        let mut data = Vec::new();
        picture
            .write_to(&mut std::io::Cursor::new(&mut data), ImageFormat::Png)
            .unwrap();
        data
    }

    #[test]
    fn a_box_art_is_downloaded_once_and_kept_smaller() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/Named_Boxarts/Game (USA).jpg");
        let asked = Cell::new(0);
        let get = |_: &str| {
            asked.set(asked.get() + 1);
            Ok(Some(png(512, 1024)))
        };

        assert_eq!(
            fetch(&path, "u", Thumbnail::Boxart, no_other, get).unwrap(),
            Fetched::Kept(path.clone())
        );
        let kept = image::open(&path).unwrap();
        assert_eq!((kept.width(), kept.height()), (128, 256));

        // kept: not asked again
        assert_eq!(
            fetch(&path, "u", Thumbnail::Boxart, no_other, get).unwrap(),
            Fetched::Kept(path.clone())
        );
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn a_title_screen_is_kept_as_the_server_has_it_unless_it_is_large() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Named_Titles/Game (USA).png");
        let small = png(160, 144);
        assert_eq!(
            fetch(&path, "u", Thumbnail::Title, no_other, |_| Ok(Some(
                small.clone()
            )))
            .unwrap(),
            Fetched::Kept(path.clone())
        );
        assert_eq!(fs::read(&path).unwrap(), small);

        let path = dir.path().join("Named_Logos/Game (USA).png");
        fetch(&path, "u", Thumbnail::Logo, no_other, |_| {
            Ok(Some(png(1024, 256)))
        })
        .unwrap();
        let kept = image::open(&path).unwrap();
        assert_eq!((kept.width(), kept.height()), (512, 128));
        assert_eq!(
            image::guess_format(&fs::read(&path).unwrap()).unwrap(),
            ImageFormat::Png
        );
    }

    #[test]
    fn a_missing_box_art_is_noted_and_no_network_notes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Named_Boxarts/Game (USA).jpg");

        // no network: an error, nothing noted, asked again next time
        assert!(
            fetch(&path, "u", Thumbnail::Boxart, no_other, |_| bail!(
                "offline"
            ))
            .is_err()
        );
        assert!(!missing_marker(&path).exists());

        // the server has none: noted, and not asked again for a month
        assert_eq!(
            fetch(&path, "u", Thumbnail::Boxart, no_other, |_| Ok(None)).unwrap(),
            Fetched::Missing
        );
        assert!(missing_marker(&path).exists());
        let asked = Cell::new(false);
        let get = |_: &str| {
            asked.set(true);
            Ok(Some(png(8, 8)))
        };
        assert_eq!(
            fetch(&path, "u", Thumbnail::Boxart, no_other, get).unwrap(),
            Fetched::Missing
        );
        assert!(!asked.get());

        // something that isn't a PNG (a server's error page) isn't kept
        let other = dir.path().join("Named_Boxarts/Other (USA).jpg");
        assert!(
            fetch(&other, "u", Thumbnail::Boxart, no_other, |_| {
                Ok(Some(b"<html>".to_vec()))
            })
            .is_err()
        );
        assert!(!other.exists() && !missing_marker(&other).exists());
    }
    fn disc(platform: Platform, id: Option<ItemId>) -> LibraryItem {
        LibraryItem {
            path: PathBuf::from("/Volumes/a/game.wbfs"),
            platform,
            kind: crate::library::ItemKind::Disc,
            name: "game".into(),
            size: 1,
            id,
            icon: None,
            in_cloud: false,
            copies: Vec::new(),
            rom: None,
            release: None,
        }
    }

    #[test]
    fn a_disc_wants_the_cover_the_drive_s_games_show() {
        let game = |id: &str| Some(ItemId::Game(id.into()));
        let mkwii: GameID = "RMCP01".parse().unwrap();
        let ww: GameID = "GZLE01".parse().unwrap();
        assert_eq!(
            art_of(&disc(Platform::Wii, game("RMCP01"))),
            Some(Art::Disc(mkwii))
        );
        // a title ID (an archive or a WAD) or no game ID: no cover
        assert_eq!(art_of(&disc(Platform::Wii, Some(ItemId::Title(1)))), None);
        assert_eq!(art_of(&disc(Platform::GameCube, None)), None);

        // the kept one first, each game once
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("covers")).unwrap();
        fs::write(
            covers::cover_path(&dir.path().join("covers"), ww),
            png(8, 8),
        )
        .unwrap();
        let items = [
            disc(Platform::Wii, game("RMCP01")),
            disc(Platform::Wii, game("RMCP01")),
            disc(Platform::GameCube, game("GZLE01")),
        ];
        assert_eq!(
            wanted(dir.path(), &items),
            vec![Art::Disc(ww), Art::Disc(mkwii)]
        );

        // in the language of the game's region, else in English
        let urls = covers::cover_urls(
            "RMCD01".parse().unwrap(),
            CoverType::Cover3D,
            PreferredLanguage::English,
        );
        assert_eq!(
            urls,
            (
                "https://art.gametdb.com/wii/cover3D/DE/RMCD01.png".to_string(),
                Some("https://art.gametdb.com/wii/cover3D/EN/RMCD01.png".to_string())
            )
        );
    }

    #[test]
    fn a_disc_s_cover_falls_back_to_english_and_is_kept_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("covers/RMCD01.png");
        let cover = png(176, 248);
        let get = |url: &str| Ok((url == "en").then(|| cover.clone()));

        assert_eq!(
            fetch_as_is(&path, "de", Some("en".into()), get).unwrap(),
            Fetched::Kept(path.clone())
        );
        assert_eq!(fs::read(&path).unwrap(), cover);

        // neither: noted, not asked again for a month
        let other = dir.path().join("covers/RMCF01.png");
        assert_eq!(
            fetch_as_is(&other, "fr", Some("en".into()), |_| Ok(None)).unwrap(),
            Fetched::Missing
        );
        assert!(missing_marker(&other).exists());
        assert_eq!(
            fetch_as_is(&other, "fr", None, |_| Ok(Some(png(8, 8)))).unwrap(),
            Fetched::Missing
        );

        // no network: nothing noted; an error page isn't kept
        let third = dir.path().join("covers/RMCE01.png");
        assert!(fetch_as_is(&third, "en", None, |_| bail!("offline")).is_err());
        assert!(fetch_as_is(&third, "en", None, |_| Ok(Some(b"<html>".to_vec()))).is_err());
        assert!(!third.exists() && !missing_marker(&third).exists());
    }
}
