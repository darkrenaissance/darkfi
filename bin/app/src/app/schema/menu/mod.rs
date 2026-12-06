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

use bs58;
use darkfi_serial::{deserialize, Encodable};
use futures::FutureExt;
use kvdb_overlay::Database as KvDb;
use std::io::Write;
use ui_consts::*;

use super::{append_joined_channel, read_joined_channels, write_joined_channels};
use crate::{
    app::{
        node::{
            create_button, create_layer, create_menu, create_shortcut, create_text,
            create_vector_art,
        },
        App,
    },
    db::AppDbPtr,
    expr,
    gfx::gfxtag,
    mesh::{
        COLOR_BLUE, COLOR_CYAN, COLOR_INACTIVE, COLOR_WALLET_SQUARE_BORDER,
        COLOR_WALLET_SQUARE_FILL,
    },
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, Role},
    scene::{SceneNodePtr, Slot},
    sfx, shape,
    theme::wire_color,
    ui::{
        emoji_picker::EmojiMeshesPtr, Button, Layer, Menu, RedrawTrigger, ShapeVertex, Shortcut,
        Text, VectorArt, VectorShape,
    },
    util::i18n::I18nBabelFish,
};

#[cfg(any(target_os = "android", feature = "emulate-android"))]
mod android_ui_consts {
    pub const CHANNEL_LABEL_X: f32 = 40.;
    pub const CHANNEL_HEADER_HEIGHT: f32 = 140.;
    pub const CHANNEL_ITEM_HEIGHT: f32 = 115.;
    pub const CHANNEL_LABEL_FONTSIZE: f32 = 46.;
    pub const BACKARROW_BG_W: f32 = 140.;
    pub const CHANNELS_TITLE_X: f32 = BACKARROW_BG_W + CHANNEL_LABEL_X;
    pub const CHANNELS_TITLE_Y: f32 = 35.;
    pub const MENU_SEP_SIZE: f32 = 3.;
    pub const MENU_HANDLE_PAD: f32 = 200.;
    pub const MENU_FADE: f32 = 1200.;
    pub const VERBLOCK_SCALE: f32 = 150.;
    pub const VERBLOCK_X: f32 = 140.;
    pub const VERBLOCK_Y: f32 = 130.;
    // Button constants
    pub const MENU_BTN_W_L: f32 = 250.;
    pub const MENU_BTN_H: f32 = 180.;
    pub const EDIT_BTN_OUTLINE_T: f32 = 2.;
    pub const BTN_TEXT_FONTSIZE: f32 = 50.;
    pub const BTN_TEXT_Y: f32 = 30.;
    pub const LABEL_LINESPACE: f32 = 60.;
    pub const WALLET_SQUARE: f32 = 200.;
    pub const WALLET_BORDER_T: f32 = 1.;
    pub const WALLET_ICON_SCALE: f32 = 13.6;
    pub const MENU_ICON_SCALE: f32 = 176.;
    pub const SETTINGS_ICON_SCALE: f32 = 78.;

    pub const DARKFI_LOGO_SCALE: f32 = 40.;
    // Button-column metrics
    pub const WRITE_BTN_H: f32 = 200.;
    pub const WRITE_ICON_X: f32 = 180.;
    pub const WRITE_ICON_Y: f32 = 220.;
    pub const SETTINGS_BTN_Y: f32 = 244.;
    pub const SETTINGS_ICON_Y: f32 = 364.;
    pub const BTN_COL_H: f32 = 680.;
}

#[cfg(any(target_os = "android", feature = "emulate-android"))]
pub mod ui_consts {
    pub use super::android_ui_consts::*;
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos", target_os = "windows"),
    not(feature = "emulate-android")
))]
pub mod ui_consts {
    pub const CHANNEL_LABEL_X: f32 = 20.;
    pub const CHANNEL_HEADER_HEIGHT: f32 = 60.;
    pub const CHANNEL_ITEM_HEIGHT: f32 = 40.;
    pub const CHANNEL_LABEL_FONTSIZE: f32 = 18.;
    pub const BACKARROW_BG_W: f32 = 80.;
    pub const CHANNELS_TITLE_X: f32 = BACKARROW_BG_W + CHANNEL_LABEL_X;
    pub const CHANNELS_TITLE_Y: f32 = 18.;
    pub const MENU_SEP_SIZE: f32 = 1.;
    pub const MENU_HANDLE_PAD: f32 = 100.;
    pub const MENU_FADE: f32 = 600.;
    pub const VERBLOCK_SCALE: f32 = 80.;
    pub const VERBLOCK_X: f32 = 80.;
    pub const OUTLINE_MINT: [f32; 4] = [0.467, 1.0, 0.745, 1.0];
    pub const VERBLOCK_Y: f32 = 75.;
    // Button constants
    pub const MENU_BTN_W_L: f32 = 110.;
    pub const MENU_BTN_H: f32 = 100.;
    pub const EDIT_BTN_OUTLINE_T: f32 = 1.;
    pub const BTN_TEXT_FONTSIZE: f32 = 20.;
    pub const BTN_TEXT_Y: f32 = 14.;
    pub const LABEL_LINESPACE: f32 = 140.;
    pub const WALLET_SQUARE: f32 = 92.5;
    pub const WALLET_BORDER_T: f32 = 0.375;
    pub const WALLET_ICON_SCALE: f32 = 6.25;
    pub const MENU_ICON_SCALE: f32 = 80.;
    pub const SETTINGS_ICON_SCALE: f32 = 28.;

    pub const DARKFI_LOGO_SCALE: f32 = 20.;
    // Button-column metrics
    pub const WRITE_BTN_H: f32 = 74.;
    pub const WRITE_ICON_X: f32 = 83.;
    pub const WRITE_ICON_Y: f32 = 70.;
    pub const SETTINGS_BTN_Y: f32 = 94.;
    pub const SETTINGS_ICON_Y: f32 = 141.;
    pub const BTN_COL_H: f32 = 299.;
}

pub mod channel;
pub mod contact;
mod edit_buttons;
pub mod edit_switch;

pub async fn make(
    app: &App,
    chat_layer: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    app_db: AppDbPtr,
    kv_db: &KvDb,
    emoji_meshes: EmojiMeshesPtr,
) {
    let window_scale = PropertyFloat32::wrap(
        &app.sg_root.lookup_node("/setting").unwrap(),
        Role::Internal,
        "win.scale",
        0,
    )
    .unwrap();

    let atom = &mut PropertyAtomicGuard::none();

    // Create contact screen
    let contact_layer = create_layer("contact_screen_layer");
    let prop = contact_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    contact_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    contact_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let contact_layer = contact_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    chat_layer.link(contact_layer.clone());
    let contact_is_visible =
        PropertyBool::wrap(&contact_layer, Role::App, "is_visible", 0).unwrap();

    // Create channel screen
    let channel_layer = create_layer("channel_screen_layer");
    let prop = channel_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    channel_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    channel_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let channel_layer = channel_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    chat_layer.link(channel_layer.clone());
    let channel_is_visible =
        PropertyBool::wrap(&channel_layer, Role::App, "is_visible", 0).unwrap();

    let mut cc = expr::Compiler::new();
    cc.add_const_f32("VERBLOCK_X", VERBLOCK_X);
    cc.add_const_f32("VERBLOCK_Y", VERBLOCK_Y);
    cc.add_const_f32("CHANNEL_HEADER_HEIGHT", CHANNEL_HEADER_HEIGHT);
    cc.add_const_f32("CHANNEL_ITEM_HEIGHT", CHANNEL_ITEM_HEIGHT);
    cc.add_const_f32("CHANNEL_LABEL_X", CHANNEL_LABEL_X);
    cc.add_const_f32("MENU_BTN_H", MENU_BTN_H);
    cc.add_const_f32("WALLET_SQUARE", WALLET_SQUARE);
    cc.add_const_f32("BTN_COL_H", BTN_COL_H);
    cc.add_const_f32("WRITE_ICON_X", WRITE_ICON_X);

    let atom = &mut PropertyAtomicGuard::none();

    // Main view
    let layer_node = create_layer("menu_layer");
    let prop = layer_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    layer_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    layer_node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let layer_node = layer_node
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    chat_layer.link(layer_node.clone());

    let menulayer_is_visible = PropertyBool::wrap(&layer_node, Role::App, "is_visible", 0).unwrap();

    // Build contact screen UI
    contact::make(
        app,
        contact_layer.clone(),
        i18n_fish,
        window_scale.clone(),
        contact_is_visible.clone(),
        channel_is_visible.clone(),
        app_db.clone(),
        kv_db,
        emoji_meshes.clone(),
    )
    .await;

    // Build channel screen UI
    channel::make(
        app,
        channel_layer.clone(),
        i18n_fish,
        window_scale.clone(),
        contact_is_visible.clone(),
        channel_is_visible.clone(),
        app_db.clone(),
        kv_db,
        emoji_meshes.clone(),
    )
    .await;

    // Create some text
    let node = create_text("channels_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHANNELS_TITLE_X).unwrap();
    prop.set_default_f32(1, CHANNELS_TITLE_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, 200.).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, CHANNEL_LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-channels-title").unwrap();
    //node.set_property_str(atom, Role::App, "text", "anon1").unwrap();
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[0.65, 0.87, 0.83, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();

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
    layer_node.link(node);

    // Main menu button bg (blue box placeholder). Same spot the back
    // button takes on the chat subscreens. It lives on the menu layer,
    // so it is only shown on the main chat screen.
    let node = create_vector_art("main_menu_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, BACKARROW_BG_W / 2.).unwrap();
    prop.set_default_f32(1, CHANNEL_HEADER_HEIGHT / 2.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, CHANNEL_HEADER_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let shape = shape::create_darkfi_logo([1., 1., 1., 1.]).scaled(DARKFI_LOGO_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    layer_node.link(node);

    // Main menu button
    let node = create_button("main_menu_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 10).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, CHANNEL_HEADER_HEIGHT).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let (slot, recvr) = Slot::new("main_menu_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            info!(target: "app::menu", "clicked main menu");
            let main_menu_layer = sg_root.lookup_node("/window/content/main_menu_layer").unwrap();
            let main_menu_is_visible =
                PropertyBool::wrap(&main_menu_layer, Role::App, "is_visible", 0).unwrap();

            let dismiss_btn = sg_root
                .lookup_node("/window/content/chat/menu_layer/main_menu_dismiss_btn")
                .unwrap();
            let dismiss_is_active =
                PropertyBool::wrap(&dismiss_btn, Role::App, "is_active", 0).unwrap();

            let atom = &mut redraw.make_guard(gfxtag!("main menu toggle"));

            let next_visible = !main_menu_is_visible.get();
            main_menu_is_visible.set(atom, next_visible);
            dismiss_is_active.set(atom, next_visible);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    layer_node.link(node);

    // Catch taps outside the shared main-menu overlay.
    // The logo button has higher priority and remains accessible.
    let node = create_button("main_menu_dismiss_btn");
    node.set_property_bool(atom, Role::App, "is_active", false).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 2).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let (dismiss_slot, dismiss_recvr) = Slot::new("chat_main_menu_dismiss");
    node.register("click", dismiss_slot).unwrap();

    let sg_root_dismiss = app.sg_root.clone();
    let redraw_dismiss = app.redraw_trigger.clone();

    let listen_dismiss = app.ex.spawn(async move {
        while dismiss_recvr.recv().await.is_ok() {
            let atom = &mut redraw_dismiss.make_guard(gfxtag!("main menu outside click"));

            sg_root_dismiss
                .lookup_node("/window/content/main_menu_layer")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_visible", false)
                .unwrap();

            sg_root_dismiss
                .lookup_node("/window/content/chat/menu_layer/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();
        }
    });
    app.tasks.lock().push(listen_dismiss);
    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    layer_node.link(node);

    // Main button layer: the right-edge button column. Tall enough to
    // hold the write button on top, the settings button in the middle
    // and the wallet square at the bottom. Children are scissored to
    // this rect, so it must cover everything it contains.
    let node = create_layer("mainbtn_layer");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHANNEL_LABEL_X).unwrap();
    let code = cc.compile("h - BTN_COL_H - CHANNEL_LABEL_X").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - 2 * CHANNEL_LABEL_X").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BTN_COL_H).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let mainlayer_node =
        node.setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    let mainlayer_is_visible =
        PropertyBool::wrap(&mainlayer_node, Role::App, "is_visible", 0).unwrap();
    layer_node.link(mainlayer_node.clone());

    let node = create_vector_art("version_block");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("CHANNEL_LABEL_X + VERBLOCK_X").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h - MENU_BTN_H - CHANNEL_LABEL_X + VERBLOCK_Y").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, VERBLOCK_SCALE).unwrap();
    let shape = shape::create_version_block([1., 0., 0.25, 1.]);

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    layer_node.link(node);

    // Write / Menu button (top of the button column, above the settings button)
    let node = create_button("write_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, WALLET_SQUARE).unwrap();
    prop.set_default_f32(3, WRITE_BTN_H).unwrap();
    //Uncomment this to see the button outline
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();
    //node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();

    let (slot, recvr) = Slot::new("write_clicked");
    node.register("click", slot).unwrap();
    let redraw = app.redraw_trigger.clone();
    let contact_is_visible =
        PropertyBool::wrap(&contact_layer, Role::App, "is_visible", 0).unwrap();
    let menulayer_is_visible1 = menulayer_is_visible.clone();
    let sg_root1 = app.sg_root.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("write_click"));
            contact_is_visible.set(atom, true);
            menulayer_is_visible1.set(atom, false);

            for (path, prop) in [
                ("/window/content/chat/contact_screen_layer/content_area/nick_edit", "text"),
                ("/window/content/chat/contact_screen_layer/content_area/secret_edit", "text"),
                ("/window/content/chat/channel_screen_layer/content_area/nick_edit", "text"),
                ("/window/content/chat/channel_screen_layer/content_area/secret_edit", "text"),
            ] {
                let node = sg_root1.lookup_node(path).unwrap();
                node.set_property_str(atom, Role::App, prop, "").unwrap();
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    mainlayer_node.link(node);

    let node = create_vector_art("write_icon");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WRITE_ICON_X").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, WRITE_ICON_Y).unwrap();
    prop.set_default_f32(2, MENU_ICON_SCALE).unwrap();
    prop.set_default_f32(3, MENU_ICON_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let shape = shape::create_menu_icon(COLOR_CYAN).scaled(MENU_ICON_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    mainlayer_node.link(node);

    // Create cancel/done edit buttons
    let btns =
        edit_buttons::create_edit_buttons(app, layer_node.clone(), &window_scale, i18n_fish).await;

    // Menu
    let node = create_menu("main_menu");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, CHANNEL_HEADER_HEIGHT).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let code = cc.compile("h - CHANNEL_HEADER_HEIGHT").unwrap();
    prop.set_default_expr(3, code).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();
    node.get_property("padding").unwrap().set_default_f32(0, CHANNEL_ITEM_HEIGHT).unwrap();

    // Class wiring onto the shared /theme tokens: the menu tracks the
    // active palette from here on (minimal palette while unloaded).
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "bg_color", &theme, "menu.bg_color").unwrap();
    wire_color(&node, "text_color", &theme, "text_color").unwrap();
    // The separator keeps its exact shipped grey default (not a token).
    let prop = node.get_property("sep_color").unwrap();
    prop.set_default_f32_multi(&[0.4, 0.4, 0.4, 0.4]).unwrap();
    wire_color(&node, "role1_color", &theme, "menu.role1_color").unwrap();
    wire_color(&node, "role2_color", &theme, "menu.role2_color").unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, CHANNEL_LABEL_FONTSIZE).unwrap();
    node.get_property("sep_size").unwrap().set_default_f32(0, MENU_SEP_SIZE).unwrap();

    let prop = node.get_property("padding").unwrap();
    prop.set_default_f32(0, CHANNEL_LABEL_X).unwrap();
    prop.set_default_f32(1, CHANNEL_ITEM_HEIGHT / 2.).unwrap();
    node.get_property("handle_padding").unwrap().set_default_f32(0, MENU_HANDLE_PAD).unwrap();
    node.set_property_f32(atom, Role::App, "fade_zone", MENU_FADE).unwrap();

    let prop = node.get_property("items").unwrap();
    for name in read_joined_channels() {
        prop.push_str(atom, Role::App, &name).unwrap();
    }

    let (slot, recvr) = Slot::new("menu_clicked");
    node.register("select", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let menu_is_visible = PropertyBool::wrap(&layer_node, Role::App, "is_visible", 0).unwrap();
    let redraw = app.redraw_trigger.clone();
    let role1_group = node.get_property("role1_group").unwrap();
    let role2_group = node.get_property("role2_group").unwrap();
    let role1_group2 = role1_group.clone();
    let role2_group2 = role2_group.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(data) = recvr.recv().await {
            let channel: String = deserialize(&data).unwrap();
            // One chat screen: retarget the chatview via set_channel.
            if let Some(node) = sg_root.lookup_node("/window/content/chat/main_chat_layer") {
                let atom = &mut redraw.make_guard(gfxtag!("channel_clicked"));
                info!(target: "app::menu", "clicked: {channel}!");
                sfx::play_click();
                role1_group2.remove_str_item(atom, Role::App, &channel);
                role2_group2.remove_str_item(atom, Role::App, &channel);
                node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
                menu_is_visible.set(atom, false);
                let chatty = node.lookup_node("/content/chatty").unwrap();
                let mut chan_data = vec![];
                channel.encode(&mut chan_data).unwrap();
                let _ = chatty.call_method("set_channel", chan_data).await;
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let menu_node = node
        .setup(|me| {
            Menu::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                app.redraw_trigger.clone(),
                app.ex.clone(),
            )
        })
        .await;
    layer_node.link(menu_node.clone());

    // Subscribe to edit_done signal to persist the joined list and unlink removed layers
    let (edit_done_slot, edit_done_recvr) = Slot::new("edit_done");
    menu_node.register("edit_done", edit_done_slot).unwrap();
    let menu_node2 = menu_node.clone();
    let redraw = app.redraw_trigger.clone();
    let role1_group = role1_group.clone();
    let role2_group = role2_group.clone();
    let edit_done_listen = app.ex.spawn(async move {
        while let Ok(data) = edit_done_recvr.recv().await {
            let deleted_items: Vec<String> = deserialize(&data).unwrap();
            // Persist the post-edit joined list (captures removals + reorders)
            let current: Vec<String> =
                menu_node2.get_property("items").unwrap().get_str_vec().unwrap();
            write_joined_channels(&current);

            // One chat screen: removed channels have no per-channel
            // scene to unlink; clear their unread markers and leave
            // their trees on disk (re-joining restores history).
            let atom = &mut redraw.make_guard(gfxtag!("edit_done cleanup"));
            for item in &deleted_items {
                role1_group.remove_str_item(atom, Role::App, item);
                role2_group.remove_str_item(atom, Role::App, item);
            }

            // Unlinking changes no property, so request a pass explicitly:
            // the parent layer re-collects child references next pass and
            // the removed layer's subtree is dropped from the output.
            redraw.trigger();

            // TODO: reload plugin so it drops un-joined channels/contacts from its maps.
            // if let Some(darkirc) = sg_root.lookup_node("/plugin/darkirc") {
            //     for item in &deleted_items {
            //         let data = serialize(item);
            //         let _ = darkirc.call_method("rescan", data).await;
            //     }
            // }
        }
    });
    app.tasks.lock().push(edit_done_listen);

    // Connect cancel/done buttons and edit_active signal
    btns.connect_edit_handlers(app, &menu_node, Some(mainlayer_is_visible.clone()));
}

pub async fn setup_wallet_button(app: &App, chat_layer: SceneNodePtr, i18n_fish: &I18nBabelFish) {
    let atom = &mut PropertyAtomicGuard::none();
    let mut cc = expr::Compiler::new();
    cc.add_const_f32("WALLET_SQUARE", WALLET_SQUARE);

    let chat_is_visible = PropertyBool::wrap(&chat_layer, Role::App, "is_visible", 0).unwrap();
    // Bottom row of the menu layer: hides while the edit bar is shown.
    let mainbtn_layer = chat_layer.lookup_node("/menu_layer/mainbtn_layer").unwrap();

    let node = create_vector_art("wallet_square");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE").unwrap();
    prop.set_expr(atom, Role::App, 0, code).unwrap();
    let code = cc.compile("h - WALLET_SQUARE").unwrap();
    prop.set_expr(atom, Role::App, 1, code).unwrap();
    prop.set_f32(atom, Role::App, 2, WALLET_SQUARE).unwrap();
    prop.set_f32(atom, Role::App, 3, WALLET_SQUARE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(WALLET_SQUARE),
        expr::const_f32(WALLET_SQUARE),
        COLOR_WALLET_SQUARE_FILL,
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(WALLET_SQUARE),
        expr::const_f32(WALLET_SQUARE),
        WALLET_BORDER_T,
        COLOR_WALLET_SQUARE_BORDER,
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    mainbtn_layer.link(node);

    // Wallet status icon (blockchain netlogo, all cyan = fully connected)
    // Centered in the wallet square at the bottom of the button column
    let node = create_vector_art("wallet_icon");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h - WALLET_SQUARE / 2").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 1.).unwrap();
    prop.set_default_f32(3, 1.).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, WALLET_ICON_SCALE).unwrap();
    let mut shape = shape::create_blockchain_netlogo1(COLOR_CYAN);
    shape.join(shape::create_blockchain_netlogo2(COLOR_CYAN));
    shape.join(shape::create_blockchain_netlogo3(COLOR_CYAN));
    shape.join(shape::create_blockchain_netlogo4(COLOR_CYAN));
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    mainbtn_layer.link(node);

    // Wallet button
    let node = create_button("wallet_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h - WALLET_SQUARE").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, WALLET_SQUARE).unwrap();
    prop.set_default_f32(3, WALLET_SQUARE).unwrap();
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();

    let (slot, recvr) = Slot::new("wallet_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let wallet_is_visible = PropertyBool::wrap(
        &sg_root.lookup_node("/window/content/wallet").unwrap(),
        Role::App,
        "is_visible",
        0,
    )
    .unwrap();
    let redraw = app.redraw_trigger.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("wallet_click"));
            wallet_is_visible.set(atom, true);
            chat_is_visible.set(atom, false);
        }
    });
    app.tasks.lock().push(listen_click);

    let renderer = app.renderer.clone();
    let redraw = app.redraw_trigger.clone();

    let wallet_btn = node.setup(|me| Button::new(me, renderer, redraw)).await;
    mainbtn_layer.link(wallet_btn.clone());

    // Back from the Channels / DMs list returns to the Wallet dashboard.
    let menu_layer = chat_layer.lookup_node("/menu_layer").unwrap();
    let node = create_shortcut("menu_list_back_shortcut");

    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();

    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("menu_list_back_pressed");
    node.register("shortcut", slot).unwrap();

    let wallet_btn_back = wallet_btn.clone();
    let listen_back = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            wallet_btn_back.trigger("click", vec![]).await.unwrap();
        }
    });

    menu_layer.push_task(listen_back);
    let node = node.setup(|me| Shortcut::new(me)).await;
    menu_layer.link(node);
}

pub async fn setup_settings_button(app: &App, chat_layer: SceneNodePtr) {
    let atom = &mut PropertyAtomicGuard::none();
    let mut cc = expr::Compiler::new();
    cc.add_const_f32("WALLET_SQUARE", WALLET_SQUARE);

    let mainlayer_node = chat_layer.lookup_node("/menu_layer/mainbtn_layer").unwrap();

    // Settings icon (middle slot of the button column, between the
    // write button above and the wallet square below)
    let node = create_vector_art("settings_icon");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, SETTINGS_ICON_Y).unwrap();
    prop.set_default_f32(2, SETTINGS_ICON_SCALE).unwrap();
    prop.set_default_f32(3, SETTINGS_ICON_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let shape = shape::create_settings(COLOR_CYAN).scaled(SETTINGS_ICON_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    mainlayer_node.link(node);

    // Settings button
    let node = create_button("settings_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - WALLET_SQUARE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, SETTINGS_BTN_Y).unwrap();
    prop.set_default_f32(2, WALLET_SQUARE).unwrap();
    prop.set_default_f32(3, WALLET_SQUARE).unwrap();
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();

    let (slot, recvr) = Slot::new("settings_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("settings_click"));
            let settings_node = sg_root.lookup_node("/window/content/settings_layer").unwrap();
            settings_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
            let chat_node = sg_root.lookup_node("/window/content/chat").unwrap();
            chat_node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
        }
    });
    app.tasks.lock().push(listen_click);

    let renderer = app.renderer.clone();
    let redraw = app.redraw_trigger.clone();

    let node = node.setup(|me| Button::new(me, renderer, redraw)).await;
    mainlayer_node.link(node);
}

fn valid_key(s: &str) -> bool {
    bs58::decode(s).into_vec().is_ok_and(|bytes| bytes.len() == 32)
}

/// Join a channel or contact (`#name` / `@name`) if needed and retarget
/// the one chat screen onto it.
pub async fn join_and_open_chat(
    sg_root: &SceneNodePtr,
    channel: &str,
    channel_vis: &PropertyBool,
    redraw: &RedrawTrigger,
) {
    let atom = &mut redraw.make_guard(gfxtag!("join_channel"));

    // One chat screen: an unknown channel is newly joined before
    // retargeting the chatview.
    let main_menu = sg_root.lookup_node("/window/content/chat/menu_layer/main_menu").unwrap();
    let items_prop = main_menu.get_property("items").unwrap();
    let is_new = !items_prop.contains_str(channel);
    if is_new {
        items_prop.push_str(atom, Role::App, channel).unwrap();
        append_joined_channel(channel);
    }

    let node = sg_root.lookup_node("/window/content/chat/main_chat_layer").unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    channel_vis.set(atom, false);
    let chatty = node.lookup_node("/content/chatty").unwrap();
    let mut chan_data = vec![];
    channel.to_string().encode(&mut chan_data).unwrap();
    let _ = chatty.call_method("set_channel", chan_data).await;

    if is_new {
        // Trigger rescan for this channel
        if let Some(darkirc) = sg_root.lookup_node("/plugin/darkirc") {
            let mut data = vec![];
            channel.to_string().encode(&mut data).unwrap();
            darkirc.call_method("rescan", data).await.unwrap();
        }
    }
}

/// Grey an add button out until its name and key are valid. When
/// `key_optional` is set, an empty key is also considered valid (public
/// channels without encryption).
pub fn setup_add_button_validity(
    app: &App,
    nickedit_node: &SceneNodePtr,
    secedit_node: &SceneNodePtr,
    add_label: SceneNodePtr,
    btns_bg: SceneNodePtr,
    btns_bg_grey: SceneNodePtr,
    valid_tag: &'static str,
    key_optional: bool,
) {
    let name_text = nickedit_node.get_property("text").unwrap();
    let key_text = secedit_node.get_property("text").unwrap();
    let name_sub = name_text.subscribe_modify();
    let key_sub = key_text.subscribe_modify();
    let redraw = app.redraw_trigger.clone();
    let nickedit_handle = nickedit_node.clone();
    let keyedit_handle = secedit_node.clone();
    let listen_valid = app.ex.spawn(async move {
        loop {
            futures::select! {
                _ = name_sub.receive().fuse() => {},
                _ = key_sub.receive().fuse() => {},
            }

            let name = nickedit_handle.get_property_str("text").unwrap();
            let key = keyedit_handle.get_property_str("text").unwrap();
            let key_valid = if key.is_empty() { key_optional } else { valid_key(&key) };
            let valid = !name.is_empty() && key_valid;

            let atom = &mut redraw.make_guard(gfxtag!(valid_tag));
            btns_bg.set_property_bool(atom, Role::App, "is_visible", valid).unwrap();
            btns_bg_grey.set_property_bool(atom, Role::App, "is_visible", !valid).unwrap();
            let color = if valid { COLOR_CYAN } else { COLOR_INACTIVE };
            let prop = add_label.get_property("text_color").unwrap();
            prop.set_f32(atom, Role::App, 0, color[0]).unwrap();
            prop.set_f32(atom, Role::App, 1, color[1]).unwrap();
            prop.set_f32(atom, Role::App, 2, color[2]).unwrap();
            prop.set_f32(atom, Role::App, 3, color[3]).unwrap();
        }
    });
    app.tasks.lock().push(listen_valid);
}
