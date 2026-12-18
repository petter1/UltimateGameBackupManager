// SPDX-FileCopyrightText: 2026 Manuel Quarneti <mq1@ik.me>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    config::{Config, PreferredLanguage},
    util::http::{download_file, download_file_with_fallback},
};
use anyhow::Result;
use itertools::Itertools;
use smol::stream::{self, Stream, StreamExt};
use std::{
    convert::identity,
    path::{Path, PathBuf},
};
use strum_macros::Display;
use wii_disc_info::{RegionCode, game_id::GameID};

#[derive(Debug, Clone, Copy, Display)]
pub enum CoverType {
    #[strum(serialize = "cover3D")]
    Cover3D,

    #[strum(serialize = "cover")]
    Cover2D,

    #[strum(serialize = "coverfull")]
    CoverFull,

    #[strum(serialize = "disc")]
    Disc,
}

#[must_use]
fn lang_str(game_id: GameID, preferred: PreferredLanguage) -> &'static str {
    match game_id.region() {
        RegionCode::SystemWiiChannels => "EN",
        RegionCode::UfouriaTheSagaNA => "EN",
        RegionCode::Germany => "DE",
        RegionCode::USA => "US",
        RegionCode::France => "FR",
        RegionCode::NetherlandsEuropeAlternateLanguages => preferred.as_str(),
        RegionCode::Italy => "IT",
        RegionCode::Japan => "JA",
        RegionCode::Korea => "KO",
        RegionCode::JapaneseImportToEuropeAustraliaAndOtherPALRegions => preferred.as_str(),
        RegionCode::AmericanImportToEuropeAustraliaAndOtherPALRegions => preferred.as_str(),
        RegionCode::JapaneseImportToUSAAndOtherNTSCRegions => "US",
        RegionCode::EuropeAndOtherPALRegionsSuchAsAustralia => preferred.as_str(),
        RegionCode::JapaneseVirtualConsoleImportToKorea => "KO",
        RegionCode::Russia => "RU",
        RegionCode::Spain => "ES",
        RegionCode::AmericanVirtualConsoleImportToKorea => "KO",
        RegionCode::AustraliaEuropeAlternateLanguages => preferred.as_str(),
        RegionCode::Scandinavia => preferred.as_str(),
        RegionCode::RepublicOfChinaTaiwanHongKongMacau => "ZH",
        RegionCode::EuropeAlternateLanguagesUSSpecialReleases => preferred.as_str(),
        RegionCode::Unknown => "EN",
    }
}

/// Where a game's cover is kept in `dir` (`<game ID>.png`); the drive's games and the library's
/// discs share the covers in the data folder's `covers`
#[must_use]
pub fn cover_path(dir: &Path, game_id: GameID) -> PathBuf {
    dir.join(game_id.as_str()).with_added_extension("png")
}

/// A game's cover on GameTDB in the language of its region, and the English one to fall back to
/// (`None` when the first is English already)
#[must_use]
pub fn cover_urls(
    game_id: GameID,
    cover_type: CoverType,
    preferred_language: PreferredLanguage,
) -> (String, Option<String>) {
    let url = |lang: &str| format!("https://art.gametdb.com/wii/{cover_type}/{lang}/{game_id}.png");
    match lang_str(game_id, preferred_language) {
        "EN" => (url("EN"), None),
        lang => (url(lang), Some(url("EN"))),
    }
}

pub async fn download_cover(
    game_id: GameID,
    cover_type: CoverType,
    dir: &Path,
    preferred_language: PreferredLanguage,
) -> Result<bool> {
    let cover_path = cover_path(dir, game_id);
    if cover_path.exists() {
        return Ok(false);
    }

    match cover_urls(game_id, cover_type, preferred_language) {
        (url, None) => download_file(&url, &cover_path).await?,
        (url, Some(fallback)) => {
            download_file_with_fallback(&url, &cover_path, &fallback).await?;
        }
    }

    Ok(true)
}

pub fn download_ui_covers(
    ids: impl IntoIterator<Item = GameID>,
    data_dir: &'static Path,
    preferred_language: PreferredLanguage,
) -> impl Stream<Item = GameID> {
    let covers_dir = data_dir.join("covers");
    let it = ids.into_iter().zip(std::iter::repeat(covers_dir));

    stream::iter(it)
        .then(move |(id, covers_dir)| async move {
            download_cover(id, CoverType::Cover3D, &covers_dir, preferred_language)
                .await
                .unwrap_or(false)
                .then_some(id)
        })
        .filter_map(identity)
}

async fn download_all_covers(
    ids: impl IntoIterator<Item = GameID>,
    pairs: &[(PathBuf, CoverType)],
    config: &Config,
) -> Vec<GameID> {
    let it = ids.into_iter().cartesian_product(pairs);

    stream::iter(it)
        .then(|(game_id, (dir, cover_type))| async move {
            download_cover(game_id, *cover_type, dir, config.preferred_language())
                .await
                .is_err()
                .then_some(game_id)
        })
        .filter_map(identity)
        .collect::<Vec<_>>()
        .await
}

pub async fn download_all_covers_for_usbloadergx(
    ids: impl IntoIterator<Item = GameID>,
    config: &Config,
) -> Vec<GameID> {
    let covers_dir = config
        .mount_point()
        .join("apps")
        .join("usbloader_gx")
        .join("images");

    let pairs = [
        (covers_dir.clone(), CoverType::Cover3D),
        (covers_dir.join("2D"), CoverType::Cover2D),
        (covers_dir.join("full"), CoverType::CoverFull),
        (covers_dir.join("disc"), CoverType::Disc),
    ];

    download_all_covers(ids, &pairs, config).await
}

pub async fn download_all_covers_for_wiiflow(
    ids: impl IntoIterator<Item = GameID>,
    config: &Config,
) -> Vec<GameID> {
    let covers_dir = config.mount_point().join("wiiflow");

    let pairs = [
        (covers_dir.join("boxcovers"), CoverType::CoverFull),
        (covers_dir.join("covers"), CoverType::Cover2D),
    ];

    download_all_covers(ids, &pairs, config).await
}
