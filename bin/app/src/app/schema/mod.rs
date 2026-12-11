/* This file is part of DarkFi (https://dark.fi)
 *
 * Copyright (C) 2020-2026 Dyne.org foundation
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as
 * published by the Free Software Foundation, either version 3 of the
 * License, or (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use std::{fs::File, io::Write, time::Instant};

use darkfi::system::msleep;

use kvdb_overlay::Database as KvDb;

use crate::{
    app::{
        locale::LOCALES,
        node::{create_button, create_layer, create_shortcut, create_text, create_vector_art},
        App,
    },
    db::AppDbPtr,
    expr::{self, Compiler},
    gfx::{gfxtag, Point},
    mesh::rgba,
    prop::{PropertyAtomicGuard, PropertyEnum, PropertyFloat32, PropertyStr, Role},
    scene::{SceneNodePtr, Slot},
    sfx, shape, theme,
    ui::{emoji_picker, Button, Layer, Shortcut, Text, VectorArt, VectorShape},
    util::i18n::I18nBabelFish,
};

pub mod chat;
pub mod menu;
use menu::channel::Channel;
pub mod settings;
pub mod test;
pub mod test_chatview;
pub mod test_edit;
pub mod test_scroll_layer;
pub mod wallet;

macro_rules! i { ($($arg:tt)*) => { info!(target: "app::schema", $($arg)*); } }
macro_rules! e { ($($arg:tt)*) => { error!(target: "app::schema", $($arg)*); } }

pub mod outbound_slot {
    pub const STATE_SLEEPING: u32 = 0;
    pub const STATE_CONNECTING: u32 = 1;
    pub const STATE_CONNECTED: u32 = 2;
    pub const STATE_DISCONNECTED: u32 = 3;
}

#[cfg(any(target_os = "android", feature = "emulate-android"))]
mod android_ui_consts {
    pub const MAIN_MENU_HEADER_HEIGHT: f32 = 140.;
    pub const MAIN_MENU_PADDING: f32 = 80.;
    pub const MAIN_MENU_OVERLAY_H: f32 = 1000.;
    pub const MAIN_MENU_BOX_OUTLINE_T: f32 = 2.;
    pub const MAIN_MENU_BTN_W: f32 = 240.;
    pub const MAIN_MENU_BTN_H: f32 = 240.;
    pub const MAIN_MENU_BTN_GAP: f32 = 20.;
    pub const MAIN_MENU_BTN_OUTLINE_T: f32 = 4.;
    pub const MAIN_MENU_THEME_LABEL_Y: f32 = 120.;
    pub const MAIN_MENU_LANG_ROW_Y: f32 = 280.;
    pub const MAIN_MENU_LANG_LABEL_Y: f32 = 320.;
    pub const MAIN_MENU_LABEL_FONTSIZE: f32 = 56.;
    pub const MAIN_MENU_CURR_THEME_FONTSIZE: f32 = 64.;
    pub const MAIN_MENU_ABOUT_Y: f32 = 480.;
    pub const MAIN_MENU_ABOUT_LABEL_Y: f32 = 520.;
    pub const MAIN_MENU_EXIT_Y: f32 = 680.;
    pub const MAIN_MENU_EXIT_LABEL_Y: f32 = 720.;
    pub const MAIN_MENU_EXIT_W: f32 = 440.;
    pub const MAIN_MENU_EXIT_H: f32 = 160.;
    pub const MAIN_MENU_OTHER_BG_W: f32 = 440.;
    pub const MAIN_MENU_OTHER_BG_H: f32 = 600.;
    pub const MAIN_MENU_ABOUT_OUTLINE_W: f32 = 440.;
    pub const MAIN_MENU_ABOUT_OUTLINE_H: f32 = 160.;
    pub const MAIN_MENU_EXIT_OUTLINE_Y: f32 = 200.;
    pub const MAIN_MENU_EXIT_OUTLINE_H: f32 = 360.;
    /// Theme switcher buttons are 1/3 smaller than the other menu
    /// buttons on android.
    pub const MAIN_MENU_THEME_BTN_W: f32 = MAIN_MENU_BTN_W * 2. / 3.;
    pub const MAIN_MENU_THEME_BTN_H: f32 = MAIN_MENU_BTN_H * 2. / 3.;
    /// Footprint of both theme switcher buttons plus the gap: the left
    /// button sits at `w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W`.
    pub const MAIN_MENU_THEME_BTNS_W: f32 = 2. * MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP;
    /// Scale of the left/right chevrons on the theme switcher buttons.
    pub const MAIN_MENU_THEME_ARROW_SCALE: f32 = 2.;
    /// Approximate width of the "THEME" label text.
    pub const MAIN_MENU_THEME_LABEL_W: f32 = 180.;
    /// Approximate width of the current theme name text.
    pub const MAIN_MENU_CURR_THEME_LABEL_W: f32 = 280.;
    pub const MAIN_MENU_LANG_LABEL_W: f32 = 240.;
    pub const MAIN_MENU_CURR_LANG_LABEL_W: f32 = 200.;
    /// Size of the centered about box.
    pub const MAIN_MENU_ABOUT_BOX_W: f32 = 640.;
    pub const MAIN_MENU_ABOUT_BOX_H: f32 = 320.;
    pub const NETSTATUS_ICON_SIZE: f32 = 140.;
    pub const NETLOGO_SCALE: f32 = 50.;
    pub const EMOJI_PICKER_ICON_SIZE: f32 = 120.;
    pub const EMOJI_PICKER_ICON_MARGIN_X: f32 = 20.;
    pub const EMOJI_PICKER_ICON_MARGIN_Y: f32 = 20.;

    pub const NETSTAT_OVERLAY_MARGIN: f32 = 20.;
    pub const NETSTAT_OVERLAY_BTN_W: f32 = 200.;
    pub const NETSTAT_OVERLAY_BTN_H: f32 = 90.;
    pub const NETSTAT_OVERLAY_BTN_FONTSIZE: f32 = 40.;

    pub const SPLASH_FONTSIZE: f32 = 52.;
    pub const SPLASH_MARGIN: f32 = 40.;

    pub const NETSTAT_OVERLAY_HEIGHT: f32 = 1120.;
    pub const NETSTAT_OVERLAY_SEP_X: f32 = 2.;
    pub const NETSTAT_OVERLAY_SEP_Y: f32 = 440.;
    pub const NETSTAT_OVERLAY_SEP_H: f32 = 2.;
    pub const NETSTAT_OVERLAY_OUTLINE_W: f32 = 4.;
    pub const NETSTAT_OVERLAY_TEXT_X: f32 = 100.;
    pub const NETSTAT_OVERLAY_TEXT_MAX: f32 = 4000.;
    pub const NETSTAT_OVERLAY_P2P_LABEL_Y: f32 = 100.;
    pub const NETSTAT_OVERLAY_OUTBOUND_LABEL_Y: f32 = 540.;
    pub const NETSTAT_OVERLAY_CONN_INFO_Y: f32 = 640.;
    pub const NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE: f32 = NETSTAT_OVERLAY_BTN_FONTSIZE;
    pub const NETSTAT_OVERLAY_OUTBOUND_STATUS_FONTSIZE: f32 =
        NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.85;
    pub const NETSTAT_OVERLAY_OUTBOUND_STATUS_TEXT_ALPHA: f32 = 0.55;
    pub const NETSTAT_OVERLAY_OUTBOUND_ROW_PITCH: f32 = NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 1.2 +
        NETSTAT_OVERLAY_OUTBOUND_STATUS_FONTSIZE * 1.2 +
        NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.5;
    pub const NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE: f32 = NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.6;
    pub const NETSTAT_OVERLAY_OUTBOUND_GLOW_DIAMETER: f32 = NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE * 3.;
    pub const CONNECTING_PULSE_MS: u64 = 1200;
    pub const NETSTAT_OVERLAY_TOGGLE_NEG_X: f32 = 240.;
    pub const NETSTAT_OVERLAY_TOGGLE_R_PAD: f32 = 40.;
    pub const NETSTAT_OVERLAY_TOGGLE_Y: f32 = 40.;
    pub const NETSTAT_OVERLAY_TOGGLE_W: f32 = 200.;
    pub const NETSTAT_OVERLAY_TOGGLE_H: f32 = 160.;
    pub const NETSTAT_OVERLAY_TOGGLE_OUTLINE_W: f32 = 2.;
    pub const NETSTAT_OVERLAY_TOGGLE_LABEL_Y: f32 = 90.;
    pub const NETSTAT_OVERLAY_TRANSPORT_Y: f32 = 240.;
    pub const NETSTAT_OVERLAY_TRANSPORT_LABEL_Y: f32 = 300.;
    pub const NETSTAT_OVERLAY_TRANSPORT_OPT_LABEL_Y: f32 = 290.;
}

#[cfg(target_os = "android")]
mod ui_consts {
    use crate::android::{get_appdata_path, get_external_storage_path};
    use std::path::PathBuf;

    pub const VID_PATH: &str = "forest_720x1280.mp4";
    pub const VID_ASPECT_RATIO: f32 = 9. / 16.;
    pub use super::android_ui_consts::*;

    pub fn get_chatdb_path() -> PathBuf {
        get_external_storage_path().join("chatdb")
    }

    pub fn get_main_db_path() -> PathBuf {
        get_appdata_path().join("db")
    }

    pub fn get_joined_channels_filename() -> PathBuf {
        get_appdata_path().join("joined.txt")
    }
}

#[cfg(not(target_os = "android"))]
mod desktop_paths {
    use std::path::PathBuf;

    pub const VID_PATH: &str = "assets/forest_1920x1080.ivf";
    pub const VID_ASPECT_RATIO: f32 = 16. / 9.;

    pub fn get_chatdb_path() -> PathBuf {
        dirs::data_local_dir().unwrap().join("darkfi/app/chatdb")
    }

    pub fn get_main_db_path() -> PathBuf {
        dirs::data_local_dir().unwrap().join("darkfi/app/db")
    }

    pub fn get_joined_channels_filename() -> PathBuf {
        dirs::cache_dir().unwrap().join("darkfi/app/joined.txt")
    }
}

#[cfg(feature = "emulate-android")]
mod ui_consts {
    pub use super::{android_ui_consts::*, desktop_paths::*};
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos", target_os = "windows"),
    not(feature = "emulate-android")
))]
mod ui_consts {
    pub const MAIN_MENU_HEADER_HEIGHT: f32 = 60.;
    pub const MAIN_MENU_PADDING: f32 = 40.;
    pub const MAIN_MENU_OVERLAY_H: f32 = 620.;
    pub const MAIN_MENU_BOX_OUTLINE_T: f32 = 1.;
    pub const MAIN_MENU_BTN_W: f32 = 120.;
    pub const MAIN_MENU_BTN_H: f32 = 120.;
    pub const MAIN_MENU_BTN_GAP: f32 = 10.;
    pub const MAIN_MENU_BTN_OUTLINE_T: f32 = 2.;
    pub const MAIN_MENU_THEME_LABEL_Y: f32 = 60.;
    pub const MAIN_MENU_LANG_ROW_Y: f32 = 200.;
    pub const MAIN_MENU_LANG_LABEL_Y: f32 = 220.;
    pub const MAIN_MENU_LABEL_FONTSIZE: f32 = 28.;
    pub const MAIN_MENU_CURR_THEME_FONTSIZE: f32 = 32.;
    pub const MAIN_MENU_ABOUT_Y: f32 = 360.;
    pub const MAIN_MENU_ABOUT_LABEL_Y: f32 = 380.;
    pub const MAIN_MENU_EXIT_Y: f32 = 460.;
    pub const MAIN_MENU_EXIT_LABEL_Y: f32 = 480.;
    pub const MAIN_MENU_EXIT_W: f32 = 220.;
    pub const MAIN_MENU_EXIT_H: f32 = 80.;
    pub const MAIN_MENU_OTHER_BG_W: f32 = 220.;
    pub const MAIN_MENU_OTHER_BG_H: f32 = 300.;
    pub const MAIN_MENU_ABOUT_OUTLINE_W: f32 = 220.;
    pub const MAIN_MENU_ABOUT_OUTLINE_H: f32 = 80.;
    pub const MAIN_MENU_EXIT_OUTLINE_Y: f32 = 100.;
    pub const MAIN_MENU_EXIT_OUTLINE_H: f32 = 180.;
    /// Theme switcher buttons match the other menu buttons on desktop.
    pub const MAIN_MENU_THEME_BTN_W: f32 = MAIN_MENU_BTN_W;
    pub const MAIN_MENU_THEME_BTN_H: f32 = MAIN_MENU_BTN_H;
    /// Footprint of both theme switcher buttons plus the gap: the left
    /// button sits at `w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W`.
    pub const MAIN_MENU_THEME_BTNS_W: f32 = 2. * MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP;
    /// Scale of the left/right chevrons on the theme switcher buttons.
    pub const MAIN_MENU_THEME_ARROW_SCALE: f32 = 1.;
    /// Approximate width of the "THEME" label text.
    pub const MAIN_MENU_THEME_LABEL_W: f32 = 90.;
    /// Approximate width of the current theme name text.
    pub const MAIN_MENU_CURR_THEME_LABEL_W: f32 = 140.;
    pub const MAIN_MENU_LANG_LABEL_W: f32 = 140.;
    pub const MAIN_MENU_CURR_LANG_LABEL_W: f32 = 120.;
    /// Size of the centered about box.
    pub const MAIN_MENU_ABOUT_BOX_W: f32 = 320.;
    pub const MAIN_MENU_ABOUT_BOX_H: f32 = 160.;
    pub const NETSTATUS_ICON_SIZE: f32 = 60.;
    pub const NETLOGO_SCALE: f32 = 25.;
    pub const EMOJI_PICKER_ICON_SIZE: f32 = 40.;
    pub const EMOJI_PICKER_ICON_MARGIN_X: f32 = 8.;
    pub const EMOJI_PICKER_ICON_MARGIN_Y: f32 = 8.;

    pub const NETSTAT_OVERLAY_MARGIN: f32 = 10.;
    pub const NETSTAT_OVERLAY_BTN_W: f32 = 100.;
    pub const NETSTAT_OVERLAY_BTN_H: f32 = 45.;
    pub const NETSTAT_OVERLAY_BTN_FONTSIZE: f32 = 20.;

    pub const SPLASH_FONTSIZE: f32 = 26.;
    pub const SPLASH_MARGIN: f32 = 20.;

    pub const NETSTAT_OVERLAY_HEIGHT: f32 = 560.;
    pub const NETSTAT_OVERLAY_SEP_X: f32 = 1.;
    pub const NETSTAT_OVERLAY_SEP_Y: f32 = 220.;
    pub const NETSTAT_OVERLAY_SEP_H: f32 = 1.;
    pub const NETSTAT_OVERLAY_OUTLINE_W: f32 = 2.;
    pub const NETSTAT_OVERLAY_TEXT_X: f32 = 50.;
    pub const NETSTAT_OVERLAY_TEXT_MAX: f32 = 2000.;
    pub const NETSTAT_OVERLAY_P2P_LABEL_Y: f32 = 50.;
    pub const NETSTAT_OVERLAY_OUTBOUND_LABEL_Y: f32 = 270.;
    pub const NETSTAT_OVERLAY_CONN_INFO_Y: f32 = 320.;
    pub const NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE: f32 = NETSTAT_OVERLAY_BTN_FONTSIZE;
    pub const NETSTAT_OVERLAY_OUTBOUND_STATUS_FONTSIZE: f32 =
        NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.85;
    pub const NETSTAT_OVERLAY_OUTBOUND_STATUS_TEXT_ALPHA: f32 = 0.55;
    pub const NETSTAT_OVERLAY_OUTBOUND_ROW_PITCH: f32 = NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 1.2 +
        NETSTAT_OVERLAY_OUTBOUND_STATUS_FONTSIZE * 1.2 +
        NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.5;
    pub const NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE: f32 = NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 0.6;
    pub const NETSTAT_OVERLAY_OUTBOUND_GLOW_DIAMETER: f32 = NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE * 3.;
    pub const CONNECTING_PULSE_MS: u64 = 1200;
    pub const NETSTAT_OVERLAY_TOGGLE_NEG_X: f32 = 120.;
    pub const NETSTAT_OVERLAY_TOGGLE_R_PAD: f32 = 20.;
    pub const NETSTAT_OVERLAY_TOGGLE_Y: f32 = 20.;
    pub const NETSTAT_OVERLAY_TOGGLE_W: f32 = 100.;
    pub const NETSTAT_OVERLAY_TOGGLE_H: f32 = 80.;
    pub const NETSTAT_OVERLAY_TOGGLE_OUTLINE_W: f32 = 1.;
    pub const NETSTAT_OVERLAY_TOGGLE_LABEL_Y: f32 = 45.;
    pub const NETSTAT_OVERLAY_TRANSPORT_Y: f32 = 120.;
    pub const NETSTAT_OVERLAY_TRANSPORT_LABEL_Y: f32 = 150.;
    pub const NETSTAT_OVERLAY_TRANSPORT_OPT_LABEL_Y: f32 = 145.;

    pub use super::desktop_paths::*;
}

pub use ui_consts::*;

pub static DEFAULT_CHANNELS: &'static [&str] =
    &["dev", "media", "hackers", "memes", "philosophy", "markets", "math", "random", "fit"];

/// Read the ordered list of joined channels/contacts (prefixed names like "#dev", "@alice").
pub fn read_joined_channels() -> Vec<String> {
    let Ok(contents) = std::fs::read_to_string(get_joined_channels_filename()) else {
        return vec![]
    };

    let mut joined = vec![];
    for line in contents.lines() {
        let line = line.trim();
        assert!(!line.is_empty());
        joined.push(line.to_string());
    }
    joined
}

/// First-run seed: write DEFAULT_CHANNELS (as "#name") if no joined file exists.
/// Idempotent and deterministic, so it is safe to call from both schema startup and the plugin.
pub fn ensure_joined_channels_seeded() {
    let path = get_joined_channels_filename();
    if path.exists() {
        return
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let defaults: Vec<String> = DEFAULT_CHANNELS.iter().map(|c| format!("#{}", c)).collect();
    let _ = std::fs::write(&path, defaults.join("\n"));
}

/// Append a single channel line to the joined file (no dedup). Ensures newline separation
/// when appending to a non-empty file that lacks a trailing newline.
pub fn write_joined_channel(name: &str) {
    let path = get_joined_channels_filename();
    let needs_newline = std::fs::read(&path)
        .map(|bytes| !bytes.is_empty() && !bytes.ends_with(b"\n"))
        .unwrap_or(false);
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap();
    if needs_newline {
        writeln!(f).unwrap();
    }
    writeln!(f, "{}", name).unwrap();
}

/// Join a channel: skip if already joined, otherwise append one line.
pub fn append_joined_channel(name: &str) {
    if read_joined_channels().iter().any(|x| x == name) {
        return
    }
    write_joined_channel(name);
}

/// Rewrite the whole joined list (used for first-run seed and main-menu edit_done sync).
pub fn write_joined_channels(items: &[String]) {
    let _ = std::fs::write(get_joined_channels_filename(), items.join("\n"));
}

/// One netstatus overlay outbound slot row
async fn build_outbound(
    app: &App,
    overlay: &SceneNodePtr,
    atom: &mut PropertyAtomicGuard,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    idx: usize,
) {
    let row_y = NETSTAT_OVERLAY_CONN_INFO_Y + idx as f32 * NETSTAT_OVERLAY_OUTBOUND_ROW_PITCH;
    let icon_r = NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE / 2.;
    let glow_d = NETSTAT_OVERLAY_OUTBOUND_GLOW_DIAMETER;

    let node = create_vector_art(&format!("outbound_status_icon_{idx}"));
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_TEXT_X).unwrap();
    prop.set_default_f32(1, row_y + (NETSTAT_OVERLAY_OUTBOUND_ROW_PITCH - icon_r * 2.) / 2.)
        .unwrap();
    prop.set_default_f32(2, icon_r * 2.).unwrap();
    prop.set_default_f32(3, icon_r * 2.).unwrap();
    node.set_property_shape(
        atom,
        Role::App,
        "shape",
        shape::create_ring([0.27, 0.4, 0.4, 1.], icon_r, icon_r * 3. / 8.)
            .offset(Point::new(icon_r, icon_r)),
    )
    .unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    overlay.link(node);

    let mut glow = VectorShape::new();
    // The glow arc is generated at half the width param.
    glow.add_radial_glow(
        expr::const_f32(glow_d / 2.),
        expr::const_f32(glow_d / 2.),
        expr::const_f32(glow_d),
        expr::const_f32(glow_d),
        32,
        0.,
        2. * std::f32::consts::PI,
        [0.27, 0.4, 0.4, 0.5],
    );
    let node = create_vector_art(&format!("outbound_status_glow_{idx}"));
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_TEXT_X + (icon_r * 2. - glow_d) / 2.).unwrap();
    prop.set_default_f32(
        1,
        row_y +
            (NETSTAT_OVERLAY_OUTBOUND_ROW_PITCH - icon_r * 2.) / 2. +
            (icon_r * 2. - glow_d) / 2.,
    )
    .unwrap();
    prop.set_default_f32(2, glow_d).unwrap();
    prop.set_default_f32(3, glow_d).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    node.set_property_shape(atom, Role::App, "shape", glow).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    overlay.link(node);

    for (name, text, font_size, color) in [
        (
            "outbound_url_{idx}",
            "tcp+tls://dasman.xyz:9600",
            NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE,
            [1., 1., 1., 1.],
        ),
        (
            "outbound_status_{idx}",
            "sleeping",
            NETSTAT_OVERLAY_OUTBOUND_STATUS_FONTSIZE,
            [1., 1., 1., NETSTAT_OVERLAY_OUTBOUND_STATUS_TEXT_ALPHA],
        ),
    ] {
        let name = name.replace("{idx}", &idx.to_string());
        let node = create_text(&name);
        let prop = node.get_property("rect").unwrap();
        prop.set_default_f32(
            0,
            NETSTAT_OVERLAY_TEXT_X + NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE * 1.875,
        )
        .unwrap();
        prop.set_default_f32(
            1,
            row_y +
                if name.starts_with("outbound_url") {
                    0.
                } else {
                    NETSTAT_OVERLAY_OUTBOUND_URL_FONTSIZE * 1.2
                },
        )
        .unwrap();
        prop.set_default_f32(2, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
        prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
        node.get_property("font_size").unwrap().set_default_f32(0, font_size).unwrap();
        node.get_property("lineheight").unwrap().set_default_f32(0, 1.2).unwrap();
        node.set_property_str(atom, Role::App, "text", text).unwrap();
        node.set_property_enum(atom, Role::App, "text_align", "left").unwrap();
        node.get_property("text_color").unwrap().set_default_f32_multi(&color).unwrap();
        node.set_property_bool(atom, Role::App, "use_i18n", false).unwrap();
        node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
        let node = node
            .setup(|me| {
                Text::new(
                    me,
                    window_scale.clone(),
                    app.renderer.clone(),
                    i18n_fish.clone(),
                    app.redraw_trigger.clone(),
                )
            })
            .await;
        overlay.link(node);
    }
}

/// Mirror a setting enum onto a label.
/// TODO: a simpler way to mirror string/enum property values.
fn watch_setting_label(
    app: &App,
    setting_node: &SceneNodePtr,
    prop_name: &'static str,
    label: PropertyStr,
) {
    let prop = setting_node.get_property(prop_name).unwrap();
    let value = PropertyEnum::wrap(setting_node, Role::App, prop_name, 0).unwrap();
    let sub = prop.subscribe_modify();
    let redraw = app.redraw_trigger.clone();
    let task = app.ex.spawn(async move {
        while sub.receive().await.is_ok() {
            let atom = &mut redraw.make_guard(gfxtag!("setting label sync"));
            label.set(atom, value.get());
        }
    });
    app.tasks.lock().push(task);
}

pub async fn make(
    app: &App,
    window: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    kv_db: KvDb,
    app_db: AppDbPtr,
) {
    let mut cc = Compiler::new();
    cc.add_const_f32("MAIN_MENU_PADDING", MAIN_MENU_PADDING);
    cc.add_const_f32("MAIN_MENU_THEME_BTN_W", MAIN_MENU_THEME_BTN_W);
    cc.add_const_f32("MAIN_MENU_THEME_BTNS_W", MAIN_MENU_THEME_BTNS_W);
    cc.add_const_f32("MAIN_MENU_THEME_LABEL_W", MAIN_MENU_THEME_LABEL_W);
    cc.add_const_f32("MAIN_MENU_CURR_THEME_LABEL_W", MAIN_MENU_CURR_THEME_LABEL_W);
    cc.add_const_f32("MAIN_MENU_LANG_LABEL_W", MAIN_MENU_LANG_LABEL_W);
    cc.add_const_f32("MAIN_MENU_CURR_LANG_LABEL_W", MAIN_MENU_CURR_LANG_LABEL_W);
    cc.add_const_f32("MAIN_MENU_ABOUT_BOX_W", MAIN_MENU_ABOUT_BOX_W);
    cc.add_const_f32("MAIN_MENU_ABOUT_BOX_H", MAIN_MENU_ABOUT_BOX_H);
    cc.add_const_f32("MAIN_MENU_HEADER_HEIGHT", MAIN_MENU_HEADER_HEIGHT);
    cc.add_const_f32("NETSTATUS_ICON_SIZE", NETSTATUS_ICON_SIZE);
    cc.add_const_f32("NETSTAT_OVERLAY_MARGIN", NETSTAT_OVERLAY_MARGIN);
    cc.add_const_f32("NETSTAT_OVERLAY_BTN_W", NETSTAT_OVERLAY_BTN_W);
    cc.add_const_f32("NETSTAT_OVERLAY_BTN_H", NETSTAT_OVERLAY_BTN_H);
    cc.add_const_f32("NETSTAT_OVERLAY_TOGGLE_NEG_X", NETSTAT_OVERLAY_TOGGLE_NEG_X);
    cc.add_const_f32("NETSTAT_OVERLAY_TOGGLE_R_PAD", NETSTAT_OVERLAY_TOGGLE_R_PAD);
    cc.add_const_f32("NETSTAT_OVERLAY_TOGGLE_W", NETSTAT_OVERLAY_TOGGLE_W);

    let atom = &mut PropertyAtomicGuard::none();

    let window_scale = PropertyFloat32::wrap(
        &app.sg_root.lookup_node("/setting").unwrap(),
        Role::App,
        "win.scale",
        0,
    )
    .unwrap();

    // Root content layer
    let content = create_layer("content");
    let prop = content.get_property("rect").unwrap();
    prop.set_default_expr(0, expr::load_var("insets_left")).unwrap();
    prop.set_default_expr(1, expr::load_var("insets_top")).unwrap();
    let code = cc.compile("w - insets_left - insets_right").unwrap();
    prop.set_default_expr(2, code).unwrap();
    let code = cc.compile("h - insets_top - insets_bottom").unwrap();
    prop.set_default_expr(3, code).unwrap();
    let window_insets = window.get_property("insets").unwrap();
    prop.add_depend(Role::App, &window_insets, 0, "insets_left");
    prop.add_depend(Role::App, &window_insets, 1, "insets_top");
    prop.add_depend(Role::App, &window_insets, 2, "insets_right");
    prop.add_depend(Role::App, &window_insets, 3, "insets_bottom");
    content.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    content.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let content =
        content.setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    window.link(content.clone());

    // Shared header below screen controls and above theme backgrounds.
    let node = create_vector_art("header_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, MAIN_MENU_HEADER_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 1.],
    );
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::load_var("h"),
        expr::load_var("w"),
        cc.compile("h + 0.5").unwrap(),
        [0.41, 0.6, 0.65, 1.],
    );
    shape.add_smooth_vertical_gradient(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        cc.compile("h / 2").unwrap(),
        [0.2, 0.2, 0.2, 0.5],
        [0.5, 0.5, 0.5, 0.],
        8,
        0.2,
    );
    node.get_property("shape").unwrap().set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content.link(node);

    // Main menu overlay, toggled by the main_menu_btn shown on the main
    // wallet and main chat screens. Sits above both sections.
    let main_menu_layer = create_layer("main_menu_layer");
    let prop = main_menu_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, MAIN_MENU_HEADER_HEIGHT).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, MAIN_MENU_OVERLAY_H).unwrap();
    main_menu_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    main_menu_layer.set_property_u32(atom, Role::App, "z_index", 10).unwrap();
    main_menu_layer.set_property_u32(atom, Role::App, "priority", 10).unwrap();
    let main_menu_layer = main_menu_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    content.link(main_menu_layer.clone());

    // Capture taps inside the menu overlay so they cannot reach
    // the underlying screens.
    let node = create_button("input_capture_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    // Back shortcut: close the main menu.
    let node = create_shortcut("main_menu_back_shortcut");

    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();

    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("main_menu_back_pressed");
    node.register("shortcut", slot).unwrap();

    let sg_root_back = app.sg_root.clone();
    let redraw_back = app.redraw_trigger.clone();
    let listen_back = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            let atom = &mut redraw_back.make_guard(gfxtag!("main menu back"));

            sg_root_back
                .lookup_node("/window/content/main_menu_layer")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_visible", false)
                .unwrap();

            // Deactivate both screen-specific outside-click catchers.
            sg_root_back
                .lookup_node("/window/content/chat/menu_layer/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();

            sg_root_back
                .lookup_node("/window/content/wallet/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();
        }
    });
    main_menu_layer.push_task(listen_back);

    let node = node.setup(|me| Shortcut::new(me)).await;
    main_menu_layer.link(node);

    // Menu box: starts below the title bar, fills half the screen width
    // and the total screen height. Blue placeholder fill.
    let node = create_vector_art("menu_box");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 0.6],
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        MAIN_MENU_BOX_OUTLINE_T,
        rgba!(0x00F0FFff),
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_text("theme_txt_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_THEME_LABEL_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-theme").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x77FFBEff)).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let label_node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    main_menu_layer.link(label_node.clone());

    let node = create_text("curr_theme_label");
    let prop = node.get_property("rect").unwrap();
    // Centered between the "THEME" label's right edge and the left
    // theme button's left edge, minus half the label's approx width.
    let code = cc
        .compile(
            "(MAIN_MENU_PADDING + MAIN_MENU_THEME_LABEL_W \
             + w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W) / 2 \
             - MAIN_MENU_CURR_THEME_LABEL_W / 2",
        )
        .unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_THEME_LABEL_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, MAIN_MENU_CURR_THEME_FONTSIZE)
        .unwrap();
    let setting_node = app.sg_root.lookup_node("/setting").unwrap();
    let curr_theme = setting_node.get_property_enum("theme").unwrap();
    node.set_property_str(atom, Role::App, "text", curr_theme).unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 1., 1., 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    let theme_label = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    watch_setting_label(app, &setting_node, "theme", theme_label);
    main_menu_layer.link(node);

    // Switch theme button (green bg). Cycles /setting/theme through
    // the registry (minimal, scifi, light); the engine-owned watcher
    // applies the live switch.
    let node = create_vector_art("theme_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_THEME_BTN_W),
        expr::const_f32(MAIN_MENU_THEME_BTN_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0x14AEB8ff),
    );
    shape.add_outline(
        expr::const_f32(MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP),
        expr::const_f32(0.),
        expr::const_f32(2. * MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP),
        expr::const_f32(MAIN_MENU_THEME_BTN_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0x14AEB8ff),
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_button("prev_theme_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("prev_theme_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked prev theme");
            let setting_node = sg_root.lookup_node("/setting").unwrap();
            let theme_prop = PropertyEnum::wrap(&setting_node, Role::User, "theme", 0).unwrap();
            let prev = {
                let names: Vec<&str> = theme::registry().iter().map(|t| t.name()).collect();
                let cur = theme_prop.get();
                let idx = names.iter().position(|n| *n == cur).unwrap_or(0);
                names[(idx + names.len() - 1) % names.len()]
            };
            let atom = &mut redraw.make_guard(gfxtag!("prev theme"));
            theme_prop.set(atom, prev);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_button("next_theme_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTN_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("next_theme_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked next theme");
            let setting_node = sg_root.lookup_node("/setting").unwrap();
            let theme_prop = PropertyEnum::wrap(&setting_node, Role::User, "theme", 0).unwrap();
            let next = {
                let names: Vec<&str> = theme::registry().iter().map(|t| t.name()).collect();
                let cur = theme_prop.get();
                let idx = names.iter().position(|n| *n == cur).unwrap_or(0);
                names[(idx + 1) % names.len()]
            };
            let atom = &mut redraw.make_guard(gfxtag!("next theme"));
            theme_prop.set(atom, next);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    // Theme switcher chevrons: the feed header's arrow with x and y
    // flipped, so they point left (prev) and right (next).
    let arrow_y = MAIN_MENU_PADDING + MAIN_MENU_THEME_BTN_H / 2.;
    let node = create_vector_art("prev_theme_arrow");
    let prop = node.get_property("rect").unwrap();
    let code = cc
        .compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W + MAIN_MENU_THEME_BTN_W / 2")
        .unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, arrow_y).unwrap();
    prop.set_default_f32(2, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    prop.set_default_f32(3, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let mut shape = VectorShape::new();
    shape.add_line(Point::new(-12., 0.), Point::new(7.5, -15.), 1., rgba!(0x00F0FFff));
    shape.add_line(Point::new(-12., 0.), Point::new(7.5, 15.), 1., rgba!(0x00F0FFff));
    let shape = shape.scaled(MAIN_MENU_THEME_ARROW_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_vector_art("next_theme_arrow");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTN_W / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, arrow_y).unwrap();
    prop.set_default_f32(2, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    prop.set_default_f32(3, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let mut shape = VectorShape::new();
    shape.add_line(Point::new(12., 0.), Point::new(-7.5, -15.), 1., rgba!(0x00F0FFff));
    shape.add_line(Point::new(12., 0.), Point::new(-7.5, 15.), 1., rgba!(0x00F0FFff));
    let shape = shape.scaled(MAIN_MENU_THEME_ARROW_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    // Language switcher
    let node = create_vector_art("lang_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_LANG_ROW_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_THEME_BTN_W),
        expr::const_f32(MAIN_MENU_THEME_BTN_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0x14AEB8ff),
    );
    shape.add_outline(
        expr::const_f32(MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP),
        expr::const_f32(0.),
        expr::const_f32(2. * MAIN_MENU_THEME_BTN_W + MAIN_MENU_BTN_GAP),
        expr::const_f32(MAIN_MENU_THEME_BTN_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0x14AEB8ff),
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_text("lang_txt_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_LANG_LABEL_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-language").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x77FFBEff)).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let label_node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    main_menu_layer.link(label_node);

    let node = create_text("curr_lang_label");
    let prop = node.get_property("rect").unwrap();
    let code = cc
        .compile(
            "(MAIN_MENU_PADDING + MAIN_MENU_LANG_LABEL_W \
             + w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W) / 2 \
             - MAIN_MENU_CURR_LANG_LABEL_W / 2",
        )
        .unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_LANG_LABEL_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, MAIN_MENU_CURR_THEME_FONTSIZE)
        .unwrap();
    let setting_node = app.sg_root.lookup_node("/setting").unwrap();
    let curr_lang = setting_node.get_property_enum("locale").unwrap();
    node.set_property_str(atom, Role::App, "text", curr_lang).unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 1., 1., 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    let lang_label = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    watch_setting_label(app, &setting_node, "locale", lang_label);
    main_menu_layer.link(node);

    let node = create_button("prev_lang_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_LANG_ROW_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("prev_lang_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked prev lang");
            let setting_node = sg_root.lookup_node("/setting").unwrap();
            let lang_prop = PropertyEnum::wrap(&setting_node, Role::User, "locale", 0).unwrap();
            let prev = {
                let cur = lang_prop.get();
                let idx = LOCALES.iter().position(|n| *n == cur).unwrap_or(0);
                LOCALES[(idx + LOCALES.len() - 1) % LOCALES.len()]
            };
            let atom = &mut redraw.make_guard(gfxtag!("prev lang"));
            lang_prop.set(atom, prev);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_button("next_lang_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTN_W").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, MAIN_MENU_LANG_ROW_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_THEME_BTN_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_THEME_BTN_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("next_lang_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked next lang");
            let setting_node = sg_root.lookup_node("/setting").unwrap();
            let lang_prop = PropertyEnum::wrap(&setting_node, Role::User, "locale", 0).unwrap();
            let next = {
                let cur = lang_prop.get();
                let idx = LOCALES.iter().position(|n| *n == cur).unwrap_or(0);
                LOCALES[(idx + 1) % LOCALES.len()]
            };
            let atom = &mut redraw.make_guard(gfxtag!("next lang"));
            lang_prop.set(atom, next);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let lang_arrow_y = MAIN_MENU_LANG_ROW_Y + MAIN_MENU_THEME_BTN_H / 2.;
    let node = create_vector_art("prev_lang_arrow");
    let prop = node.get_property("rect").unwrap();
    let code = cc
        .compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTNS_W + MAIN_MENU_THEME_BTN_W / 2")
        .unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, lang_arrow_y).unwrap();
    prop.set_default_f32(2, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    prop.set_default_f32(3, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let mut shape = VectorShape::new();
    shape.add_line(Point::new(-12., 0.), Point::new(7.5, -15.), 1., rgba!(0x00F0FFff));
    shape.add_line(Point::new(-12., 0.), Point::new(7.5, 15.), 1., rgba!(0x00F0FFff));
    let shape = shape.scaled(MAIN_MENU_THEME_ARROW_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_vector_art("next_lang_arrow");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - MAIN_MENU_PADDING - MAIN_MENU_THEME_BTN_W / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, lang_arrow_y).unwrap();
    prop.set_default_f32(2, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    prop.set_default_f32(3, 30. * MAIN_MENU_THEME_ARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let mut shape = VectorShape::new();
    shape.add_line(Point::new(12., 0.), Point::new(-7.5, -15.), 1., rgba!(0x00F0FFff));
    shape.add_line(Point::new(12., 0.), Point::new(-7.5, 15.), 1., rgba!(0x00F0FFff));
    let shape = shape.scaled(MAIN_MENU_THEME_ARROW_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_button("about_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_ABOUT_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_ABOUT_OUTLINE_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_ABOUT_OUTLINE_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("about_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked about");
            let atom = &mut redraw.make_guard(gfxtag!("about"));
            let main_menu_layer = sg_root.lookup_node("/window/content/main_menu_layer").unwrap();
            main_menu_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();

            // Deactivate both logo-side dismissal catchers.
            sg_root
                .lookup_node("/window/content/chat/menu_layer/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();
            sg_root
                .lookup_node("/window/content/wallet/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();

            let about_layer = sg_root.lookup_node("/window/content/about_layer").unwrap();
            about_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_button("exit_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_EXIT_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_EXIT_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_EXIT_H).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("about_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            i!("clicked exit");
            #[cfg(target_os = "android")]
            crate::android::exit_app();
            #[cfg(not(target_os = "android"))]
            miniquad::window::request_quit();
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_vector_art("other_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_ABOUT_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_OTHER_BG_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_OTHER_BG_H).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_ABOUT_OUTLINE_W),
        expr::const_f32(MAIN_MENU_ABOUT_OUTLINE_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0x14AEB8ff),
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_EXIT_OUTLINE_Y),
        expr::const_f32(MAIN_MENU_EXIT_W),
        expr::const_f32(MAIN_MENU_EXIT_OUTLINE_H),
        MAIN_MENU_BTN_OUTLINE_T,
        rgba!(0xFF284Eff),
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_menu_layer.link(node);

    let node = create_text("about_btn_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_ABOUT_LABEL_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_ABOUT_OUTLINE_W).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-about").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x14AEB8ff)).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    let theme_label = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    main_menu_layer.link(node);

    let node = create_text("exit_btn_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, MAIN_MENU_PADDING).unwrap();
    prop.set_default_f32(1, MAIN_MENU_EXIT_LABEL_Y).unwrap();
    prop.set_default_f32(2, MAIN_MENU_EXIT_W).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-exit-app").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0xFF284Eff)).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    let theme_label = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    main_menu_layer.link(node);

    // About overlay, opened by the about button: app version and
    // commit hash in a box centered on the screen, styled like the
    // main menu. A full-screen capture button hides it on any click.
    let about_layer = create_layer("about_layer");
    let prop = about_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    about_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    about_layer.set_property_u32(atom, Role::App, "z_index", 20).unwrap();
    about_layer.set_property_u32(atom, Role::App, "priority", 20).unwrap();
    let about_layer = about_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    content.link(about_layer.clone());

    // Final Android Back fallback.
    // Visible overlays and screen layers get first opportunity to handle Back.
    #[cfg(target_os = "android")]
    {
        let node = create_shortcut("root_back_shortcut");
        node.set_property_str(atom, Role::App, "key", "back").unwrap();
        node.set_property_u32(atom, Role::App, "priority", 0).unwrap();

        let (slot, recvr) = Slot::new("root_back_pressed");
        node.register("shortcut", slot).unwrap();

        let listen_back = app.ex.spawn(async move {
            while recvr.recv().await.is_ok() {
                crate::android::move_to_background();
            }
        });

        content.push_task(listen_back);

        let node = node.setup(|me| Shortcut::new(me)).await;
        content.link(node);
    }

    let node = create_button("about_capture_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let (slot, recvr) = Slot::new("about_capture_clicked");
    node.register("click", slot).unwrap();
    let listen_click = ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            let atom = &mut redraw.make_guard(gfxtag!("about capture"));
            let about_layer = sg_root.lookup_node("/window/content/about_layer").unwrap();
            about_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    about_layer.link(node);

    // Back shortcut: close the About overlay.
    let node = create_shortcut("about_back_shortcut");

    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();

    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("about_back_pressed");
    node.register("shortcut", slot).unwrap();

    let about_layer_back = about_layer.clone();
    let redraw_back = app.redraw_trigger.clone();

    let listen_back = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            let atom = &mut redraw_back.make_guard(gfxtag!("about back"));
            about_layer_back.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
        }
    });
    about_layer.push_task(listen_back);

    let node = node.setup(|me| Shortcut::new(me)).await;
    about_layer.link(node);

    let node = create_vector_art("about_box");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w / 2 - MAIN_MENU_ABOUT_BOX_W / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h / 2 - MAIN_MENU_ABOUT_BOX_H / 2").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, MAIN_MENU_ABOUT_BOX_W).unwrap();
    prop.set_default_f32(3, MAIN_MENU_ABOUT_BOX_H).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_ABOUT_BOX_W),
        expr::const_f32(MAIN_MENU_ABOUT_BOX_H),
        [0., 0., 0., 0.6],
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(MAIN_MENU_ABOUT_BOX_W),
        expr::const_f32(MAIN_MENU_ABOUT_BOX_H),
        MAIN_MENU_BOX_OUTLINE_T,
        rgba!(0x00F0FFff),
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    about_layer.link(node);

    let node = create_text("about_version_label");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w / 2 - MAIN_MENU_ABOUT_BOX_W / 2 + MAIN_MENU_PADDING").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h / 2 - MAIN_MENU_ABOUT_BOX_H / 2 + MAIN_MENU_ABOUT_BOX_H / 4").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", env!("CARGO_PKG_VERSION")).unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x77FFBEff)).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    about_layer.link(node);

    let node = create_text("about_commit_label");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w / 2 - MAIN_MENU_ABOUT_BOX_W / 2 + MAIN_MENU_PADDING").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h / 2 - MAIN_MENU_ABOUT_BOX_H / 2 + MAIN_MENU_ABOUT_BOX_H / 2").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_MENU_LABEL_FONTSIZE).unwrap();
    let commit = option_env!("COMMITISH").unwrap_or("unknown");
    node.set_property_str(atom, Role::App, "text", commit).unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 1., 1., 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    about_layer.link(node);

    // The first-run splash and the king video background are theme
    // content, not baseline structure: the scifi theme owns both (see
    // `theme::scifi`, design D12). The minimal baseline ships
    // neither.

    let emoji_meshes = emoji_picker::EmojiMeshes::new(app.renderer.clone(), EMOJI_PICKER_ICON_SIZE);

    emoji_meshes.clone().start_make();

    // Initialize default channels if the table is empty
    if app_db.channels().await.expect("cannot read channels").is_empty() {
        for channel_name in DEFAULT_CHANNELS {
            let channel = Channel { name: channel_name.to_string(), secret: None };
            app_db.channel_insert(&channel).await.expect("cannot seed channel");
        }
    }

    // Seed the joined-channels file with defaults on first run.
    ensure_joined_channels_seeded();

    // Create chat container layer
    let chat_layer = create_layer("chat");
    let prop = chat_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    chat_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    chat_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    chat_layer.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let chat_layer = chat_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    content.link(chat_layer.clone());

    let netlayer_node = create_layer("netstatus_layer");
    let prop = netlayer_node.get_property("rect").unwrap();
    let code = cc.compile("w - NETSTATUS_ICON_SIZE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    //prop.set_default_f32(2, NETSTATUS_ICON_SIZE).unwrap();
    //prop.set_default_f32(3, NETSTATUS_ICON_SIZE).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 1000.).unwrap();
    netlayer_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    netlayer_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Input priority: below the connectivity menu, above outside-click dismissal.
    netlayer_node.set_property_u32(atom, Role::App, "priority", 3).unwrap();
    let netlayer_node = netlayer_node
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    chat_layer.link(netlayer_node.clone());

    // Full-screen outside-click catcher. Its input priority is below the
    // connectivity controls but above the chat content, preventing clicks
    // outside the menu from reaching the channel underneath.
    let dismiss_layer = create_layer("netstatus_dismiss_layer");
    let prop = dismiss_layer.get_property("rect").unwrap();

    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    dismiss_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    dismiss_layer.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    dismiss_layer.set_property_u32(atom, Role::App, "priority", 2).unwrap();

    let dismiss_layer = dismiss_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;

    chat_layer.link(dismiss_layer.clone());

    let node = create_vector_art("net0");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_f32(1, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, NETLOGO_SCALE).unwrap();
    let mut shape = shape::create_netlogo1([1., 0., 0.25, 1.]);
    shape.join(shape::create_netlogo2([0.27, 0.4, 0.4, 1.]));
    shape.join(shape::create_netlogo3([0.27, 0.4, 0.4, 1.]));
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let net0_node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(net0_node);

    let node = create_vector_art("net1");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_f32(1, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, NETLOGO_SCALE).unwrap();
    let mut shape = shape::create_netlogo1([0.49, 0.57, 1., 1.]);
    shape.join(shape::create_netlogo2([0.49, 0.57, 1., 1.]));
    shape.join(shape::create_netlogo3([0.27, 0.4, 0.4, 1.]));
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let net1_node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(net1_node);

    let node = create_vector_art("net2");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_f32(1, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, NETLOGO_SCALE).unwrap();
    let mut shape = shape::create_netlogo1([0., 0.94, 1., 1.]);
    shape.join(shape::create_netlogo2([0., 0.94, 1., 1.]));
    shape.join(shape::create_netlogo3([0., 0.94, 1., 1.]));
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let net2_node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(net2_node);

    let node = create_vector_art("net3");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_f32(1, NETSTATUS_ICON_SIZE / 2.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, NETLOGO_SCALE).unwrap();
    let mut shape = shape::create_netlogo1([0., 0.94, 1., 1.]);
    shape.join(shape::create_netlogo2([0., 0.94, 1., 1.]));
    shape.join(shape::create_netlogo3([0., 0.94, 1., 1.]));
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let net3_node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(net3_node);

    // netstat-klik icon (visual feedback when reconnect button is clicked)
    let klik_color = [0., 0.5, 1., 1.]; // Blue
    let node = create_vector_art("netstat_klik");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, NETSTATUS_ICON_SIZE).unwrap();
    prop.set_default_f32(3, NETSTATUS_ICON_SIZE).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    // Above other icons
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(NETSTATUS_ICON_SIZE),
        expr::const_f32(NETSTATUS_ICON_SIZE),
        klik_color,
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let netstat_klik_node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(netstat_klik_node.clone());

    // Reconnect Button (overlaid on netstatus icons)
    let node = create_button("reconnect_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, NETSTATUS_ICON_SIZE).unwrap();
    prop.set_default_f32(3, NETSTATUS_ICON_SIZE).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let ex = app.ex.clone();
    let ex_fade = app.ex.clone();
    let (slot, recvr) = Slot::new("reconnect_clicked");
    node.register("click", slot).unwrap();
    let reconnect_task = ex.spawn(async move {
        let mut _conn_info_task = None;
        while let Ok(_) = recvr.recv().await {
            i!("Reconnect button clicked");

            // Toggle the overlay layer. The open fade is theme content:
            // the active theme's watcher animates `alpha` (see
            // theme::scifi); minimal opens without a fade.
            let overlay = sg_root.lookup_node("/window/content/chat/netstatus_overlay").unwrap();
            let is_visible = overlay.get_property_bool("is_visible").unwrap();
            if !is_visible {
                sfx::play_cloak();
            }
            let atom = &mut redraw.make_guard(gfxtag!("netstatus overlay toggle"));
            overlay.set_property_bool(atom, Role::App, "is_visible", !is_visible).unwrap();

            let dismiss_layer =
                sg_root.lookup_node("/window/content/chat/netstatus_dismiss_layer").unwrap();

            dismiss_layer.set_property_bool(atom, Role::App, "is_visible", !is_visible).unwrap();

            if !is_visible {
                // Sync with current settings
                let setting_node = sg_root.lookup_node("/setting").unwrap();
                let transport = PropertyEnum::wrap(&setting_node, Role::User, "net.transport", 0)
                    .unwrap()
                    .get();
                overlay
                    .lookup_node("/transport_sel_tcp")
                    .unwrap()
                    .set_property_bool(atom, Role::App, "is_visible", transport == "tcp")
                    .unwrap();
                overlay
                    .lookup_node("/transport_sel_tor")
                    .unwrap()
                    .set_property_bool(atom, Role::App, "is_visible", transport == "tor")
                    .unwrap();
                let chat_is_enabled =
                    setting_node.get_property("chat.is_enabled").unwrap().get_bool(0).unwrap();
                let toggle_text = if chat_is_enabled { "net-on" } else { "net-off" };
                overlay
                    .lookup_node("/toggle_label")
                    .unwrap()
                    .set_property_str(atom, Role::App, "text", toggle_text)
                    .unwrap();

                // While the overlay is shown, keep the outbound slot rows
                // in sync with the darkirc outbound peers.
                let sg_root2 = sg_root.clone();
                let redraw2 = redraw.clone();
                _conn_info_task = Some(ex_fade.spawn(async move {
                    let Some(darkirc) = sg_root2.lookup_node("/plugin/darkirc") else {
                        e!("DarkIrc plugin has not been loaded");
                        return
                    };
                    let overlay =
                        sg_root2.lookup_node("/window/content/chat/netstatus_overlay").unwrap();
                    let outbound_peers = darkirc.get_property("outbound_peers").unwrap();
                    let outbound_peers_sub = outbound_peers.subscribe_modify();
                    let outbound_states = darkirc.get_property("outbound_slot_states").unwrap();

                    let mut icons = vec![];
                    let mut glows = vec![];
                    let mut url_texts = vec![];
                    let mut status_texts = vec![];
                    for idx in 0..outbound_peers.get_len() {
                        icons.push(
                            overlay.lookup_node(format!("/outbound_status_icon_{idx}")).unwrap(),
                        );
                        glows.push(
                            overlay.lookup_node(format!("/outbound_status_glow_{idx}")).unwrap(),
                        );
                        let url_node = overlay.lookup_node(format!("/outbound_url_{idx}")).unwrap();
                        url_texts.push(PropertyStr::wrap(&url_node, Role::App, "text", 0).unwrap());
                        let status_node =
                            overlay.lookup_node(format!("/outbound_status_{idx}")).unwrap();
                        status_texts
                            .push(PropertyStr::wrap(&status_node, Role::App, "text", 0).unwrap());
                    }

                    let mut pulse_epoch: Option<Instant> = None;

                    loop {
                        let atom = &mut redraw2.make_guard(gfxtag!("conn_info update"));
                        let mut connecting = false;
                        let factor = match pulse_epoch {
                            Some(epoch) => {
                                let elapsed = epoch.elapsed().as_millis() as f32;
                                let cycle = elapsed % CONNECTING_PULSE_MS as f32;
                                (std::f32::consts::PI * cycle / CONNECTING_PULSE_MS as f32).sin()
                            }
                            None => 0.,
                        };
                        for idx in 0..outbound_peers.get_len() {
                            // No url for this slot yet: empty line.
                            let url =
                                outbound_peers.get_str_opt(idx).unwrap_or(None).unwrap_or_default();
                            let state = outbound_states
                                .get_u32_opt(idx)
                                .unwrap_or(None)
                                .unwrap_or(outbound_slot::STATE_SLEEPING);
                            let dialing = state == outbound_slot::STATE_CONNECTING;
                            connecting |= dialing;
                            let (icon_color, glow_color) = match state {
                                outbound_slot::STATE_SLEEPING => {
                                    ([0.27, 0.4, 0.4, 1.], [0.27, 0.4, 0.4, 0.5])
                                }
                                outbound_slot::STATE_CONNECTING => {
                                    ([1., 0.84, 0., factor], [1., 0.84, 0., 0.5 * factor])
                                }
                                outbound_slot::STATE_CONNECTED => {
                                    ([0.2, 1., 0.6, 1.], [0.2, 1., 0.6, 0.5])
                                }
                                outbound_slot::STATE_DISCONNECTED => {
                                    ([1., 0., 0.25, 1.], [1., 0., 0.25, 0.5])
                                }
                                _ => panic!("outbound_slot: unknown state {state}"),
                            };
                            let icon_r = NETSTAT_OVERLAY_OUTBOUND_ICON_SIZE / 2.;
                            let icon_shape = if state == outbound_slot::STATE_SLEEPING {
                                shape::create_ring(icon_color, icon_r, icon_r * 3. / 8.)
                                    .offset(Point::new(icon_r, icon_r))
                            } else {
                                shape::create_circle(icon_color)
                                    .scaled(icon_r)
                                    .offset(Point::new(icon_r, icon_r))
                            };
                            icons[idx]
                                .set_property_shape(atom, Role::App, "shape", icon_shape)
                                .unwrap();
                            glows[idx]
                                .set_property_bool(
                                    atom,
                                    Role::App,
                                    "is_visible",
                                    state != outbound_slot::STATE_SLEEPING,
                                )
                                .unwrap();
                            let glow_d = NETSTAT_OVERLAY_OUTBOUND_GLOW_DIAMETER;
                            let mut glow = VectorShape::new();
                            // The glow arc is generated at half the width param.
                            glow.add_radial_glow(
                                expr::const_f32(glow_d / 2.),
                                expr::const_f32(glow_d / 2.),
                                expr::const_f32(glow_d),
                                expr::const_f32(glow_d),
                                32,
                                0.,
                                2. * std::f32::consts::PI,
                                glow_color,
                            );
                            glows[idx].set_property_shape(atom, Role::App, "shape", glow).unwrap();
                            let status = match state {
                                outbound_slot::STATE_SLEEPING => "sleeping",
                                outbound_slot::STATE_CONNECTING => "connecting...",
                                outbound_slot::STATE_CONNECTED => "connected",
                                outbound_slot::STATE_DISCONNECTED => "disconnected",
                                _ => panic!("outbound_slot: unknown state {state}"),
                            };
                            status_texts[idx].set(atom, status);
                            url_texts[idx].set(atom, url);
                        }

                        if connecting {
                            if pulse_epoch.is_none() {
                                pulse_epoch = Some(Instant::now());
                            }
                        } else {
                            pulse_epoch = None;
                        }

                        // Wait for the next state change, pulsing while
                        // dialing. `true` means stop (publisher gone).
                        let recv = async { outbound_peers_sub.receive().await.is_err() };
                        let stop = if connecting {
                            let tick = async {
                                msleep(CONNECTING_PULSE_MS / 24).await;
                                false
                            };
                            smol::future::race(recv, tick).await
                        } else {
                            recv.await
                        };
                        if stop {
                            break
                        }
                    }
                }));
            } else {
                // Hiding cancels the conn_info listener
                _conn_info_task = None;
            }
        }
    });
    app.tasks.lock().push(reconnect_task);

    let reconnect_btn =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    netlayer_node.link(reconnect_btn.clone());

    // Route outside taps through the existing reconnect handler so overlay
    // visibility and connection-info listener cleanup remain centralized.
    let node = create_button("netstatus_dismiss_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let (slot, recvr) = Slot::new("netstatus_dismiss");
    node.register("click", slot).unwrap();

    let reconnect_btn_clone = reconnect_btn.clone();
    let listen_dismiss = ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            reconnect_btn_clone.trigger("click", vec![]).await.unwrap();
        }
    });

    dismiss_layer.push_task(listen_dismiss);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;

    dismiss_layer.link(node);

    // Overlay layer toggled by the netstatus logo. Sits on top of everything
    // except the header strip, so the logo stays visible and clickable.
    let overlay_node = create_layer("netstatus_overlay");
    let prop = overlay_node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_MARGIN).unwrap();
    prop.set_default_f32(1, NETSTATUS_ICON_SIZE + NETSTAT_OVERLAY_MARGIN).unwrap();
    let code = cc.compile("w - 2 * NETSTAT_OVERLAY_MARGIN").unwrap();
    prop.set_default_expr(2, code).unwrap();
    //let code = cc.compile("h - NETSTATUS_ICON_SIZE - 2 * NETSTAT_OVERLAY_MARGIN").unwrap();
    //prop.set_default_expr(3, code).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_HEIGHT).unwrap();
    overlay_node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    overlay_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Highest input priority among the connectivity-related layers.
    overlay_node.set_property_u32(atom, Role::App, "priority", 4).unwrap();
    let overlay_node = overlay_node
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    chat_layer.link(overlay_node.clone());

    // Input capture: swallow clicks on empty space inside the connectivity
    // overlay so they cannot reach the full-screen outside-click dismiss layer.
    // Interactive menu buttons have higher priority and are handled first.
    let node = create_button("netstatus_menu_capture");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;

    overlay_node.link(node);

    // Back shortcut: when the overlay is shown, pressing back just hides it
    // instead of navigating back. The overlay layer has a higher priority
    // than the subscreen layers, so this swallows the key first. It reuses
    // the reconnect button's click handler so the hide path stays shared.
    let node = create_shortcut("back_shortcut");
    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("back_pressed");
    node.register("shortcut", slot).unwrap();
    let reconnect_btn_clone = reconnect_btn.clone();
    let listen_back = ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            reconnect_btn_clone.trigger("click", vec![]).await.unwrap();
        }
    });
    overlay_node.push_task(listen_back);

    let node = node.setup(|me| Shortcut::new(me)).await;
    overlay_node.link(node);

    // Placeholder single-color background filling the whole overlay
    let node = create_vector_art("overlay_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0.1, 0.1, 0.7],
    );
    shape.add_filled_box(
        expr::const_f32(NETSTAT_OVERLAY_SEP_X),
        expr::const_f32(NETSTAT_OVERLAY_SEP_Y),
        expr::load_var("w"),
        expr::const_f32(NETSTAT_OVERLAY_SEP_Y + NETSTAT_OVERLAY_SEP_H),
        [0., 0.94, 1., 1.],
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        NETSTAT_OVERLAY_OUTLINE_W,
        [0., 0.94, 1., 1.],
    );
    shape.add_filled_box(
        cc.compile("w - NETSTAT_OVERLAY_TOGGLE_NEG_X").unwrap(),
        expr::const_f32(NETSTAT_OVERLAY_TOGGLE_Y),
        cc.compile("w - NETSTAT_OVERLAY_TOGGLE_R_PAD").unwrap(),
        expr::const_f32(NETSTAT_OVERLAY_TOGGLE_Y + NETSTAT_OVERLAY_TOGGLE_H),
        [0., 0.12, 0.08, 1.],
    );
    shape.add_outline(
        cc.compile("w - NETSTAT_OVERLAY_TOGGLE_NEG_X").unwrap(),
        expr::const_f32(NETSTAT_OVERLAY_TOGGLE_Y),
        cc.compile("w - NETSTAT_OVERLAY_TOGGLE_R_PAD").unwrap(),
        expr::const_f32(NETSTAT_OVERLAY_TOGGLE_Y + NETSTAT_OVERLAY_TOGGLE_H),
        NETSTAT_OVERLAY_TOGGLE_OUTLINE_W,
        [0.08, 0.68, 0.72, 1.],
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    overlay_node.link(node);

    let node = create_text("p2p_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_TEXT_X).unwrap();
    prop.set_default_f32(1, NETSTAT_OVERLAY_P2P_LABEL_Y).unwrap();
    prop.set_default_f32(2, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, NETSTAT_OVERLAY_BTN_FONTSIZE)
        .unwrap();
    node.set_property_str(atom, Role::App, "text", "net-p2p").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "left").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[0.47, 1., 0.75, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    overlay_node.link(node);

    let node = create_text("toggle_label");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - NETSTAT_OVERLAY_TOGGLE_NEG_X").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, NETSTAT_OVERLAY_TOGGLE_LABEL_Y).unwrap();
    prop.set_default_f32(2, NETSTAT_OVERLAY_TOGGLE_W).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, NETSTAT_OVERLAY_BTN_FONTSIZE)
        .unwrap();
    node.set_property_str(atom, Role::App, "text", "net-on").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[0.08, 0.68, 0.72, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    let toggle_text = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    let setting_node = app.sg_root.lookup_node("/setting").unwrap();
    let chat_is_enabled = setting_node.get_property("chat.is_enabled").unwrap();
    if !chat_is_enabled.get_bool(0).unwrap() {
        toggle_text.set(atom, "net-off");
    }
    overlay_node.link(node);

    // Create the p2p toggle button
    let node = create_button("p2p_toggle_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - NETSTAT_OVERLAY_TOGGLE_NEG_X").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, NETSTAT_OVERLAY_TOGGLE_Y).unwrap();
    prop.set_default_f32(2, NETSTAT_OVERLAY_TOGGLE_W).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_TOGGLE_H).unwrap();
    let (slot, recvr) = Slot::new("toggle_p2p");
    node.register("click", slot).unwrap();
    let redraw = app.redraw_trigger.clone();
    let listen_click = ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let is_enabled = chat_is_enabled.get_bool(0).unwrap();
            i!("toggle_p2p from {is_enabled} to {}", !is_enabled);
            let atom = &mut redraw.make_guard(gfxtag!("toggle_p2p"));
            if is_enabled {
                toggle_text.set(atom, "net-off");
            } else {
                toggle_text.set(atom, "net-on");
            }
            chat_is_enabled.set_bool(atom, Role::User, 0, !is_enabled).unwrap();
        }
    });
    overlay_node.push_task(listen_click);
    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    overlay_node.link(node);

    let node = create_text("transport_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_TEXT_X).unwrap();
    prop.set_default_f32(1, NETSTAT_OVERLAY_TRANSPORT_LABEL_Y).unwrap();
    prop.set_default_f32(2, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, NETSTAT_OVERLAY_BTN_FONTSIZE)
        .unwrap();
    node.set_property_str(atom, Role::App, "text", "net-transport").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "left").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[0.47, 1., 0.75, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    overlay_node.link(node);

    // Transport selector: one segment per option, the filled toggle is moved
    // onto the selected one
    let transport_opts = ["tcp", "tor"];
    let net_transport = PropertyEnum::wrap(&setting_node, Role::User, "net.transport", 0).unwrap();
    let transport_selected = net_transport.get();
    let mut transport_sel_nodes = vec![];
    for (idx, opt) in transport_opts.iter().enumerate() {
        let node = create_vector_art(&format!("transport_sel_{opt}"));
        let prop = node.get_property("rect").unwrap();
        let code = cc
            .compile(&format!(
                "w - NETSTAT_OVERLAY_TOGGLE_R_PAD - {} * NETSTAT_OVERLAY_TOGGLE_W",
                transport_opts.len() - idx
            ))
            .unwrap();
        prop.set_default_expr(0, code).unwrap();
        prop.set_default_f32(1, NETSTAT_OVERLAY_TRANSPORT_Y).unwrap();
        prop.set_default_f32(2, NETSTAT_OVERLAY_TOGGLE_W).unwrap();
        prop.set_default_f32(3, NETSTAT_OVERLAY_TOGGLE_H).unwrap();
        node.set_property_bool(atom, Role::App, "is_visible", *opt == transport_selected).unwrap();
        node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
        let mut shape = VectorShape::new();
        shape.add_filled_box(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::load_var("h"),
            [0., 0.12, 0.08, 1.],
        );
        shape.add_outline(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::load_var("h"),
            NETSTAT_OVERLAY_TOGGLE_OUTLINE_W,
            [0.08, 0.68, 0.72, 1.],
        );
        node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
        let node = node
            .setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
            .await;
        overlay_node.link(node.clone());
        transport_sel_nodes.push(node);
    }

    for (idx, opt) in transport_opts.iter().enumerate() {
        let node = create_text(&format!("transport_opt_{opt}"));
        let prop = node.get_property("rect").unwrap();
        let code = cc
            .compile(&format!(
                "w - NETSTAT_OVERLAY_TOGGLE_R_PAD - {} * NETSTAT_OVERLAY_TOGGLE_W",
                transport_opts.len() - idx
            ))
            .unwrap();
        prop.set_default_expr(0, code).unwrap();
        prop.set_default_f32(1, NETSTAT_OVERLAY_TRANSPORT_OPT_LABEL_Y).unwrap();
        prop.set_default_f32(2, NETSTAT_OVERLAY_TOGGLE_W).unwrap();
        prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
        node.get_property("font_size")
            .unwrap()
            .set_default_f32(0, NETSTAT_OVERLAY_BTN_FONTSIZE)
            .unwrap();
        node.set_property_str(atom, Role::App, "text", *opt).unwrap();
        node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
        node.get_property("text_color")
            .unwrap()
            .set_default_f32_multi(&[0.90, 0.90, 0.90, 1.])
            .unwrap();
        node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
        let node = node
            .setup(|me| {
                Text::new(
                    me,
                    window_scale.clone(),
                    app.renderer.clone(),
                    i18n_fish.clone(),
                    app.redraw_trigger.clone(),
                )
            })
            .await;
        overlay_node.link(node);
    }

    for (idx, opt) in transport_opts.iter().enumerate() {
        let node = create_button(&format!("transport_btn_{opt}"));
        node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
        node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
        let prop = node.get_property("rect").unwrap();
        let code = cc
            .compile(&format!(
                "w - NETSTAT_OVERLAY_TOGGLE_R_PAD - {} * NETSTAT_OVERLAY_TOGGLE_W",
                transport_opts.len() - idx
            ))
            .unwrap();
        prop.set_default_expr(0, code).unwrap();
        prop.set_default_f32(1, NETSTAT_OVERLAY_TRANSPORT_Y).unwrap();
        prop.set_default_f32(2, NETSTAT_OVERLAY_TOGGLE_W).unwrap();
        prop.set_default_f32(3, NETSTAT_OVERLAY_TOGGLE_H).unwrap();
        let (slot, recvr) = Slot::new(&format!("transport_select_{opt}"));
        node.register("click", slot).unwrap();
        let redraw = app.redraw_trigger.clone();
        let sel_nodes = transport_sel_nodes.clone();
        let net_transport = net_transport.clone();
        let opt = *opt;
        let listen_click = ex.spawn(async move {
            while let Ok(_) = recvr.recv().await {
                i!("transport_select_{opt}");
                let atom = &mut redraw.make_guard(gfxtag!("transport_select"));
                for (j, sel_node) in sel_nodes.iter().enumerate() {
                    sel_node.set_property_bool(atom, Role::App, "is_visible", j == idx).unwrap();
                }
                net_transport.set(atom, opt);
            }
        });
        overlay_node.push_task(listen_click);
        let node = node
            .setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
            .await;
        overlay_node.link(node);
    }

    let node = create_text("outbound_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, NETSTAT_OVERLAY_TEXT_X).unwrap();
    prop.set_default_f32(1, NETSTAT_OVERLAY_OUTBOUND_LABEL_Y).unwrap();
    prop.set_default_f32(2, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    prop.set_default_f32(3, NETSTAT_OVERLAY_TEXT_MAX).unwrap();
    node.get_property("font_size")
        .unwrap()
        .set_default_f32(0, NETSTAT_OVERLAY_BTN_FONTSIZE)
        .unwrap();
    node.set_property_str(atom, Role::App, "text", "net-outbound").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "left").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[0.47, 1., 0.75, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let node = node
        .setup(|me| {
            Text::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
            )
        })
        .await;
    overlay_node.link(node);

    // Outbound slot rows
    for idx in 0..3 {
        build_outbound(app, &overlay_node, atom, &window_scale, i18n_fish, idx).await;
    }

    menu::make(app, chat_layer.clone(), i18n_fish, app_db.clone(), &kv_db, emoji_meshes.clone())
        .await;

    // The single chat screen; channel switching goes through
    // `set_channel` instead of per-channel layers.
    chat::make(
        &app.sg_root,
        &app.renderer,
        &app.ex,
        chat_layer.clone(),
        &kv_db,
        i18n_fish,
        emoji_meshes.clone(),
        app.redraw_trigger.clone(),
    )
    .await;

    wallet::make(app, content.clone(), i18n_fish).await;

    settings::make(app, content.clone(), i18n_fish).await;

    // Setup the wallet and settings buttons after their target layers exist
    menu::setup_wallet_button(app, chat_layer.clone(), i18n_fish).await;
    menu::setup_settings_button(app, chat_layer).await;

    // @@@ Debug stuff @@@
    //let chatview_node = app.sg_root.lookup_node("/window/content/chat/dev_chat_layer").unwrap();
    //chatview_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    //let menu_node = app.sg_root.lookup_node("/window/content/chat/menu_layer").unwrap();
    //menu_node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
}
