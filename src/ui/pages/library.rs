// SPDX-FileCopyrightText: 2026 Yanik Fuchs <yanik.fuchs@me.com>
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    consoles::QrInstallOf,
    library::{ItemId, ItemKind, LibraryItem, Platform, RomInfo},
    link::protocol::Console,
    message::Message,
    romdb::{self, Match},
    state::AppState,
    ui::components::{
        my_button::{MyButtonKind, my_button},
        my_card::my_card,
        my_group::my_group,
    },
};
use iced::{
    Alignment, Element, Length, Theme, padding,
    widget::{
        Column, Row, button, column, container, image, row, scrollable, space, text, text_input,
        tooltip,
    },
};
use lucide_icons::Icon;
use size::Size;

pub fn library(state: &AppState) -> Element<'_, Message> {
    let library = &state.library;

    let titlebar = row![
        text_input("Search", &library.search)
            .on_input(Message::SearchLibrary)
            .width(200),
        space::horizontal(),
        library.scanning.then(|| text("Scanning…")),
        library
            .shown_drive_games()
            .any(|item| !item.in_cloud && presence(item, state).is_empty())
            .then(|| tooltip(
                my_button::<Message>()
                    .icon(Icon::HardDriveUpload)
                    .label("Copy all to drive")
                    .on_press(Message::CopyShownToDrive),
                my_card("Copy the Wii and GameCube games shown here that aren't on the drive yet"),
                tooltip::Position::Bottom
            )),
        tooltip(
            my_button::<Message>()
                .icon(Icon::RefreshCw)
                .kind(MyButtonKind::Toolbar)
                .on_press(Message::ScanLibrary),
            my_card("Scan the sources again"),
            tooltip::Position::Bottom
        ),
        tooltip(
            my_button::<Message>()
                .icon(Icon::FolderOpen)
                .kind(MyButtonKind::Toolbar)
                .on_press(Message::ToggleRomSources),
            my_card("Sources: the folders with your games"),
            tooltip::Position::Bottom
        ),
    ]
    .spacing(5)
    .padding(10)
    .align_y(Alignment::Center);

    let chips = Row::with_children(
        std::iter::once(chip("All", library.platform.is_none(), None)).chain(
            library
                .platforms()
                .into_iter()
                .map(|p| chip(p.label(), library.platform == Some(p), Some(p))),
        ),
    )
    .spacing(5)
    .padding(padding::horizontal(10))
    .wrap();

    let sources =
        (library.show_sources || state.config.rom_sources().is_empty()).then(|| sources(state));

    let body: Element<'_, Message> = if state.config.rom_sources().is_empty() {
        space().into()
    } else if library.items.is_empty() {
        text(if library.scanning {
            "Scanning the sources…"
        } else {
            "No games found in the sources."
        })
        .into()
    } else {
        library
            .visible()
            .map(|item| item_row(item, state))
            .collect::<Column<'_, _>>()
            .spacing(8)
            .into()
    };

    column![
        titlebar,
        chips,
        scrollable(
            column![sources, body]
                .spacing(10)
                .padding(padding::all(10).right(20))
                .width(Length::Fill)
        )
    ]
    .spacing(5)
    .into()
}

fn chip(
    label: &'static str,
    active: bool,
    platform: Option<Platform>,
) -> Element<'static, Message> {
    my_button::<Message>()
        .label(label)
        .kind(if active {
            MyButtonKind::Primary
        } else {
            MyButtonKind::Secondary
        })
        .on_press(Message::FilterLibrary(platform))
        .into()
}

fn sources(state: &AppState) -> Element<'_, Message> {
    let list = state
        .config
        .rom_sources()
        .iter()
        .map(|source| {
            row![
                text(source.display().to_string()).width(Length::Fill),
                my_button::<Message>()
                    .icon(Icon::Trash)
                    .kind(MyButtonKind::Danger)
                    .on_press(Message::RemoveRomSource(source.clone())),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into()
        })
        .collect::<Column<'_, _>>()
        .spacing(5);

    let hint = state.config.rom_sources().is_empty().then(|| {
        text(
            "Add the folders where your games, ROMs, CIAs and WADs are. They are scanned \
             by file name; files that are only in the cloud are not downloaded.",
        )
        .size(12)
    });

    my_group(
        "Sources",
        column![
            hint,
            list,
            my_button::<Message>()
                .icon(Icon::FolderPlus)
                .label("Add folder")
                .on_press(Message::PickRomSource)
        ]
        .spacing(10),
    )
    .icon(Icon::FolderOpen)
    .into()
}

fn placeholder_icon(platform: Platform) -> Icon {
    match platform {
        Platform::N3ds => Icon::Gamepad2,
        Platform::Wii | Platform::GameCube | Platform::WiiU => Icon::Disc3,
        _ => Icon::Joystick,
    }
}

/// Where an item is already: the online consoles and the selected drive
fn presence(item: &LibraryItem, state: &AppState) -> Vec<String> {
    match &item.id {
        Some(ItemId::Title(id)) => state
            .consoles
            .having_title(*id)
            .map(|entry| entry.label.clone())
            .collect(),
        Some(ItemId::Game(id)) => match &state.games {
            crate::games::games_state::GamesState::Loaded(games)
                if games.get_all_game_ids().any(|g| g.as_str() == id) =>
            {
                let drive = state.config.mount_point();
                vec![
                    drive
                        .file_name()
                        .unwrap_or(drive.as_os_str())
                        .to_string_lossy()
                        .into_owned(),
                ]
            }
            _ => Vec::new(),
        },
        None => Vec::new(),
    }
}

/// One button per online 3DS
fn install_buttons<'a>(item: &'a LibraryItem, state: &'a AppState) -> Element<'a, Message> {
    state
        .consoles
        .entries
        .iter()
        .filter(|entry| entry.online && entry.info.console() == Some(Console::N3ds))
        .map(|entry| {
            Element::from(
                my_button::<Message>()
                    .icon(Icon::Download)
                    .label(&entry.label)
                    .on_press(Message::InstallOnConsole(item.path.clone(), entry.addr)),
            )
        })
        .chain(std::iter::once(
            tooltip(
                my_button::<Message>()
                    .icon(Icon::QrCode)
                    .on_press(Message::ShowQrInstall(QrInstallOf::Cia(item.path.clone()))),
                my_card("Install with FBI on a 3DS without vcinject Link: QR code"),
                tooltip::Position::Bottom,
            )
            .into(),
        ))
        .collect::<Row<'_, _>>()
        .spacing(5)
        .into()
}

fn item_row<'a>(item: &'a LibraryItem, state: &'a AppState) -> Element<'a, Message> {
    let icon: Element<'_, Message> = match &item.icon {
        Some(handle) => image(handle).width(48).height(48).into(),
        None => container(
            if item.kind == ItemKind::SdBackup {
                Icon::MemoryStick
            } else {
                placeholder_icon(item.platform)
            }
            .widget()
            .size(28),
        )
        .center(48)
        .into(),
    };

    let mut details = vec![item.platform.label().to_string()];
    details.push(
        match item.kind {
            ItemKind::Cia => "CIA",
            ItemKind::Cart => "game card",
            ItemKind::Disc => "disc",
            ItemKind::Wad => "WAD",
            ItemKind::WiiUTitle => "title",
            ItemKind::Rom => "ROM",
            ItemKind::SdBackup => "SD card backup",
            ItemKind::Archive => "archive",
        }
        .to_string(),
    );
    details.push(Size::from_bytes(item.size).to_string());
    if item.in_cloud {
        details.push("in the cloud".to_string());
    }
    if !item.copies.is_empty() {
        details.push(format!("{} copies", item.copies.len() + 1));
    }
    if let Some(rom) = &item.rom {
        details.push(rom_verdict(rom));
    }

    let on = presence(item, state);
    let status: Element<'_, Message> = if on.is_empty() {
        if item.is_drive_game() {
            my_button::<Message>()
                .icon(Icon::HardDriveUpload)
                .label("Copy to drive")
                .on_press(Message::CopyToDrive(item.path.clone()))
                .into()
        } else if item.kind == ItemKind::Cia {
            install_buttons(item, state)
        } else {
            space().into()
        }
    } else {
        text(format!("✓ {}", on.join(", "))).size(12).into()
    };

    let details: Element<'_, Message> = match &item.rom {
        Some(rom) => {
            let details = tooltip(
                text(details.join(" · ")).size(12),
                my_card(text(rom_checksums(item, rom)).size(12)),
                tooltip::Position::Bottom,
            );
            match release_link(rom) {
                Some(link) => row![details, link]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into(),
                None => details.into(),
            }
        }
        None => text(details.join(" · ")).size(12).into(),
    };

    row![
        icon,
        column![text(item.title()), details]
            .spacing(2)
            .width(Length::Fill),
        status
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

/// What the game database says about a ROM
fn rom_verdict(rom: &RomInfo) -> String {
    match &rom.identified {
        Some(found) => match found.how {
            Match::Verified => "✓ good dump (No-Intro)".to_string(),
            Match::Crc32 => "CRC32 in No-Intro, SHA-1 not".to_string(),
            Match::Serial => format!(
                "probably {} (other dump, hack or translation)",
                found.release
            ),
        },
        None => "not in No-Intro".to_string(),
    }
}

/// A link to the release's entry in libretro-database, for a ROM that is a known dump
fn release_link(rom: &RomInfo) -> Option<Element<'_, Message>> {
    let found = rom.identified.as_ref()?;
    if found.how == Match::Serial || !romdb::has_release_page(found.platform) {
        return None;
    }

    fn style(theme: &Theme, status: button::Status) -> button::Style {
        button::Style {
            text_color: theme.palette().primary,
            ..button::text(theme, status)
        }
    }

    let link = button(
        row![
            Icon::ExternalLink.widget().size(12),
            text("libretro-database").size(12)
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .style(style)
    .padding(0)
    .on_press_with(|| Message::OpenRelease(found.platform, found.release.clone()));

    Some(
        tooltip(
            link,
            my_card(text("The release's entry, with its checksums and serial").size(12)),
            tooltip::Position::Bottom,
        )
        .into(),
    )
}

/// The file, checksums and serial of a ROM, for the tooltip
fn rom_checksums(item: &LibraryItem, rom: &RomInfo) -> String {
    let file = item
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut lines = vec![
        file,
        format!("CRC32 {:08X}", rom.crc32),
        format!("SHA-1 {}", rom.sha1),
    ];
    if let Some(serial) = &rom.serial {
        lines.push(format!("Serial {serial}"));
    }
    lines.join("\n")
}
