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
use darkfi_serial::{async_trait, deserialize, SerialDecodable, SerialEncodable};
use kvdb_overlay::Database as KvDb;
use ui_consts::*;

macro_rules! d { ($($arg:tt)*) => { debug!(target: "app::contact", $($arg)*); } }
macro_rules! i { ($($arg:tt)*) => { info!(target: "app::contact", $($arg)*); } }
macro_rules! w { ($($arg:tt)*) => { warn!(target: "app::contact", $($arg)*); } }
macro_rules! e { ($($arg:tt)*) => { error!(target: "app::contact", $($arg)*); } }

#[derive(Clone, Debug, SerialEncodable, SerialDecodable)]
pub struct Contact {
    pub name: String,
    /// Contact's dm_chacha_public key (base58-decoded)
    pub public: [u8; 32],
}

use super::{
    super::chat, edit_buttons, edit_switch::edit_switch, join_and_open_chat, read_joined_channels,
    setup_add_button_validity, valid_key, write_joined_channels, BTN_PAD_X, BTN_TEXT_Y,
    CHANNEL_ITEM_HEIGHT,
};
use crate::{
    app::{
        node::{
            create_button, create_layer, create_menu, create_shortcut, create_singleline_edit,
            create_text, create_vector_art,
        },
        App,
    },
    db::AppDbPtr,
    expr,
    gfx::gfxtag,
    mesh::{COLOR_CYAN, COLOR_INACTIVE, COLOR_MINT, COLOR_MINT_OP, MINT_BTN_GRADIENT},
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, Role},
    scene::{Pimpl, SceneNodePtr, Slot},
    shape,
    theme::wire_color,
    ui::{
        emoji_picker::EmojiMeshesPtr, BaseEdit, BaseEditType, Button, Layer, Menu, ShapeVertex,
        Shortcut, Text, UIObject, VectorArt, VectorShape,
    },
    util::{clipboard, i18n::I18nBabelFish},
};

#[cfg(any(target_os = "android", feature = "emulate-android"))]
mod android_ui_consts {
    pub const LABEL_X: f32 = 40.;
    pub const LABEL_LINESPACE: f32 = 125.;
    pub const LABEL_FONTSIZE: f32 = 45.;
    pub const CONTACTS_ICON_SCALE: f32 = 29.;
    pub const CHANNELS_ICON_SCALE: f32 = 20.;
    pub const MENU_SEP_SIZE: f32 = 3.;
    pub const MENU_HANDLE_PAD: f32 = 110.;
    pub const MENU_FADE: f32 = 250.;
    pub const VERBLOCK_SCALE: f32 = 150.;
    pub const VERBLOCK_X: f32 = 180.;
    pub const VERBLOCK_Y: f32 = 80.;
    pub const CHATEDIT_PAD: f32 = 38.;
    pub const CHATEDIT_HEIGHT: f32 = 115.;
    pub const TEXTBAR_BASELINE: f32 = EDIT_FONTSIZE * 0.7;
    pub const EDIT_FONTSIZE: f32 = 40.;
    pub const LIST_FONTSIZE: f32 = 44.;
    pub const BTN_FONTSIZE: f32 = 36.5;
    pub const CHATEDIT_CURSOR_ASCENT: f32 = EDIT_FONTSIZE * 0.7;
    pub const CHATEDIT_CURSOR_DESCENT: f32 = EDIT_FONTSIZE * 0.35;
    pub const CHATEDIT_SELECT_ASCENT: f32 = 50.;
    pub const CHATEDIT_SELECT_DESCENT: f32 = 20.;
    pub const CHATEDIT_HANDLE_DESCENT: f32 = 10.;
    pub const ACTION_PADDING: f32 = 32.;
    pub const ACTION_SPACING: f32 = 8.;
    pub const HEADER_HEIGHT: f32 = 140.;
    pub const BACKARROW_SCALE: f32 = 30.;
    pub const BACKARROW_X: f32 = 70.;
    pub const BACKARROW_Y: f32 = 70.;
    pub const BACKARROW_BG_W: f32 = 140.;
    pub const CONTENT_MARGIN: f32 = 30.;
    pub const COPY_WIDTH: f32 = 200.;
    pub const COPY_SCALE: f32 = 35.;
    pub const COPY_BTN_SIZE: f32 = CHATEDIT_HEIGHT;
    pub const PUBKEY_FONTSIZE: f32 = 36.;
    pub const PUBKEY_LABEL_FONTSIZE: f32 = 30.;
    pub const PUBKEY_LABEL_LINEHEIGHT: f32 = 1.5;
    pub const CONTENT_OUTLINE_SIZE: f32 = 0.5;
    pub const BACK_SEP_W: f32 = 1.;
    pub const CHANNELS_TAB_ICON_X: f32 = CHATEDIT_PAD + 0.9 * CHANNELS_ICON_SCALE;
    pub const CONTACTS_TAB_ICON_X: f32 = CHATEDIT_PAD + 0.9 * CONTACTS_ICON_SCALE;
    pub const CHANNELS_TAB_LABEL_X: f32 = CHANNELS_TAB_ICON_X + CHANNELS_ICON_SCALE + 12.;
    pub const CONTACTS_TAB_LABEL_X: f32 = CONTACTS_TAB_ICON_X + CONTACTS_ICON_SCALE + 8.5;
}

#[cfg(target_os = "android")]
pub mod ui_consts {
    pub use super::android_ui_consts::*;
}

#[cfg(feature = "emulate-android")]
pub mod ui_consts {
    pub use super::android_ui_consts::*;
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos", target_os = "windows"),
    not(feature = "emulate-android")
))]
pub mod ui_consts {
    pub const LABEL_X: f32 = 20.;
    pub const LABEL_LINESPACE: f32 = 55.;
    pub const LABEL_FONTSIZE: f32 = 22.;
    pub const CONTACTS_ICON_SCALE: f32 = 14.5;
    pub const CHANNELS_ICON_SCALE: f32 = 10.;
    pub const MENU_SEP_SIZE: f32 = 1.;
    pub const MENU_HANDLE_PAD: f32 = 80.;
    pub const MENU_FADE: f32 = 130.;
    pub const CHATEDIT_PAD: f32 = 20.;
    pub const CHATEDIT_HEIGHT: f32 = 50.;
    pub const TEXTBAR_BASELINE: f32 = FONTSIZE * 0.7;
    pub const FONTSIZE: f32 = 18.;
    pub const EDIT_FONTSIZE: f32 = FONTSIZE * 0.95;
    pub const LIST_FONTSIZE: f32 = FONTSIZE;
    pub const BTN_FONTSIZE: f32 = FONTSIZE * 0.95;
    pub const CHATEDIT_CURSOR_ASCENT: f32 = FONTSIZE * 0.7;
    pub const CHATEDIT_CURSOR_DESCENT: f32 = FONTSIZE * 0.35;
    pub const CHATEDIT_SELECT_ASCENT: f32 = 30.;
    pub const CHATEDIT_SELECT_DESCENT: f32 = 10.;
    pub const CHATEDIT_HANDLE_DESCENT: f32 = 35.;
    pub const ACTION_PADDING: f32 = 8.;
    pub const ACTION_SPACING: f32 = 4.;
    pub const HEADER_HEIGHT: f32 = 60.;
    pub const CONTENT_MARGIN: f32 = 15.;
    pub const BACKARROW_SCALE: f32 = 15.;
    pub const BACKARROW_X: f32 = 38.;
    pub const BACKARROW_Y: f32 = 30.;
    pub const BACKARROW_BG_W: f32 = 80.;
    pub const COPY_WIDTH: f32 = 100.;
    pub const COPY_SCALE: f32 = 15.;
    pub const COPY_BTN_SIZE: f32 = CHATEDIT_HEIGHT;
    pub const PUBKEY_FONTSIZE: f32 = 15.;
    pub const PUBKEY_LABEL_FONTSIZE: f32 = 10.;
    pub const PUBKEY_LABEL_LINEHEIGHT: f32 = 1.5;
    pub const CONTENT_OUTLINE_SIZE: f32 = 0.3;
    pub const BACK_SEP_W: f32 = 0.5;
    pub const CHANNELS_TAB_ICON_X: f32 = CHATEDIT_PAD + 0.9 * CHANNELS_ICON_SCALE;
    pub const CONTACTS_TAB_ICON_X: f32 = CHATEDIT_PAD + 0.9 * CONTACTS_ICON_SCALE;
    pub const CHANNELS_TAB_LABEL_X: f32 = CHANNELS_TAB_ICON_X + CHANNELS_ICON_SCALE + 6.;
    pub const CONTACTS_TAB_LABEL_X: f32 = CONTACTS_TAB_ICON_X + CONTACTS_ICON_SCALE + 4.25;
}

async fn unfocus_editors(content: &SceneNodePtr) {
    for name in ["nick_edit", "secret_edit"] {
        let node = content.lookup_node(format!("/content_area/{name}")).unwrap();
        node.call_method("unfocus", vec![]).await.unwrap();
    }
}

pub async fn make(
    app: &App,
    content: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    window_scale: PropertyFloat32,
    contact_is_visible: PropertyBool,
    channel_is_visible: PropertyBool,
    app_db: AppDbPtr,
    kv_db: &KvDb,
    emoji_meshes: EmojiMeshesPtr,
) -> SceneNodePtr {
    let mut cc = expr::Compiler::new();
    cc.add_const_f32("CHATEDIT_PAD", CHATEDIT_PAD);
    cc.add_const_f32("CHATEDIT_HEIGHT", CHATEDIT_HEIGHT);
    cc.add_const_f32("LABEL_LINESPACE", LABEL_LINESPACE);
    cc.add_const_f32("HEADER_HEIGHT", HEADER_HEIGHT);
    cc.add_const_f32("CONTENT_MARGIN", CONTENT_MARGIN);
    cc.add_const_f32("CONTACTS_ICON_SCALE", CONTACTS_ICON_SCALE);
    cc.add_const_f32("CHANNELS_ICON_SCALE", CHANNELS_ICON_SCALE);
    cc.add_const_f32("CHANNELS_TAB_LABEL_X", CHANNELS_TAB_LABEL_X);
    cc.add_const_f32("CHANNELS_TAB_ICON_X", CHANNELS_TAB_ICON_X);
    cc.add_const_f32("CONTENT_OUTLINE_SIZE", CONTENT_OUTLINE_SIZE);
    cc.add_const_f32("BTN_PAD_X", BTN_PAD_X);
    cc.add_const_f32("COPY_WIDTH", COPY_WIDTH);
    cc.add_const_f32("COPY_BTN_SIZE", COPY_BTN_SIZE);
    cc.add_const_f32("PUBKEY_FONTSIZE", PUBKEY_FONTSIZE);
    cc.add_const_f32("CHANNEL_ITEM_HEIGHT", CHANNEL_ITEM_HEIGHT);
    cc.add_const_f32("MENU_FADE", MENU_FADE);

    let atom = &mut PropertyAtomicGuard::none();

    // Create back arrow
    let node = create_vector_art("back_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, BACKARROW_X).unwrap();
    prop.set_default_f32(1, BACKARROW_Y).unwrap();
    prop.set_default_f32(2, BACKARROW_SCALE).unwrap();
    prop.set_default_f32(3, BACKARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let shape = shape::create_back_arrow([0., 1., 1., 1.]).scaled(BACKARROW_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content.link(node);

    // Create back button
    let node = create_button("back_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 10).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, HEADER_HEIGHT).unwrap();

    let sg_root = app.sg_root.clone();
    let contact_vis = contact_is_visible.clone();
    let channel_vis = channel_is_visible.clone();
    let redraw = app.redraw_trigger.clone();
    let menu_node = sg_root.lookup_node("/window/content/chat/menu_layer").unwrap();
    let netstatus_layer = sg_root.lookup_node("/window/content/chat/netstatus_layer").unwrap();
    let content_go = content.clone();
    let goback = async move || {
        info!(target: "app::chat", "clicked back");
        let atom = &mut redraw.make_guard(gfxtag!("go back action"));

        unfocus_editors(&content_go).await;

        menu_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
        netstatus_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();

        contact_vis.set(atom, false);
        channel_vis.set(atom, false);
    };

    let (slot, recvr) = Slot::new("back_clicked");
    node.register("click", slot).unwrap();
    let goback2 = goback.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            goback2().await;
        }
    });
    content.push_task(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content.link(node);

    // Create shortcut to go back as well
    let node = create_shortcut("back_shortcut");
    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();
    // Not sure what was eating my keys. This is a workaround.
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("back_pressed");
    node.register("shortcut", slot).unwrap();
    let listen_enter = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            goback().await;
        }
    });
    content.push_task(listen_enter);

    let node = node.setup(|me| Shortcut::new(me)).await;
    content.link(node);

    let content_area_node = create_layer("content_area");
    let prop = content_area_node.get_property("rect").unwrap();
    prop.set_default_f32(0, CONTENT_MARGIN).unwrap();
    prop.set_default_f32(1, HEADER_HEIGHT + CONTENT_MARGIN).unwrap();
    prop.set_default_expr(2, cc.compile("w - 2. * CONTENT_MARGIN").unwrap()).unwrap();
    prop.set_expr(
        atom,
        Role::App,
        3,
        cc.compile("h - HEADER_HEIGHT - CONTENT_MARGIN - 25.").unwrap(),
    )
    .unwrap();
    content_area_node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    content_area_node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    let content_area = content_area_node
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    content.link(content_area.clone());
    let content_area_rect_prop = content_area.get_property("rect").unwrap();

    // Contacts label bg
    let node = create_vector_art("contacts_label_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();

    let x1 = expr::const_f32(0.);
    let y1 = expr::const_f32(0.);
    let x2 = expr::load_var("w");
    let y2 = cc.compile("LABEL_LINESPACE").unwrap();
    let (color1, color2) = ([0., 0.11, 0.11, 0.], [0., 0., 0., 0.]);
    let mut verts = vec![
        ShapeVertex::new(x1.clone(), y1.clone(), color1),
        ShapeVertex::new(x2.clone(), y1.clone(), color1),
        ShapeVertex::new(x1.clone(), y2.clone(), color2),
        ShapeVertex::new(x2, y2, color2),
    ];
    let mut indices = vec![0, 2, 1, 1, 2, 3];
    shape.verts.append(&mut verts);
    shape.indices.append(&mut indices);

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("active_tab_overlay");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        cc.compile("CONTENT_OUTLINE_SIZE").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        cc.compile("w / 2").unwrap(),
        cc.compile("CONTENT_OUTLINE_SIZE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    shape.add_outline(
        cc.compile("w / 2 - CONTENT_OUTLINE_SIZE").unwrap(),
        expr::const_f32(0.),
        cc.compile("w / 2").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("active_tab_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        cc.compile("w / 2").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        [0., 0., 0., 0.5],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("inactive_tab_overlay");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        cc.compile("w / 2").unwrap(),
        expr::const_f32(0.),
        expr::load_var("w"),
        cc.compile("LABEL_LINESPACE").unwrap(),
        [0.3, 0.3, 0.3, 0.2],
    );
    shape.add_outline(
        cc.compile("w / 2").unwrap(),
        expr::const_f32(0.),
        cc.compile("w / 2 + CONTENT_OUTLINE_SIZE").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_INACTIVE,
    );
    shape.add_outline(
        cc.compile("w / 2").unwrap(),
        expr::const_f32(0.),
        expr::load_var("w"),
        cc.compile("CONTENT_OUTLINE_SIZE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_INACTIVE,
    );
    shape.add_outline(
        cc.compile("w - CONTENT_OUTLINE_SIZE").unwrap(),
        expr::const_f32(0.),
        expr::load_var("w"),
        cc.compile("LABEL_LINESPACE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_INACTIVE,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("input_area_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let code = cc.compile("8. * CHATEDIT_PAD + 4. * CHATEDIT_HEIGHT").unwrap();
    prop.set_default_expr(3, code).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        cc.compile("1").unwrap(),
        expr::const_f32(0.),
        cc.compile("w - 1").unwrap(),
        expr::load_var("h"),
        [0., 0., 0., 0.5],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("fullscreen_label_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_outline(
        cc.compile("w - CONTENT_OUTLINE_SIZE").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    shape.add_outline(
        expr::const_f32(0.),
        cc.compile("h - CONTENT_OUTLINE_SIZE").unwrap(),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );

    shape.add_outline(
        expr::const_f32(0.),
        cc.compile("LABEL_LINESPACE").unwrap(),
        cc.compile("CONTENT_OUTLINE_SIZE").unwrap(),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    shape.add_outline(
        cc.compile("w - CONTENT_OUTLINE_SIZE").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    shape.add_outline(
        cc.compile("w / 2").unwrap(),
        cc.compile("LABEL_LINESPACE").unwrap(),
        expr::load_var("w"),
        cc.compile("LABEL_LINESPACE + CONTENT_OUTLINE_SIZE").unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );
    // second horizontal line + gradient
    shape.add_outline(
        expr::const_f32(0.),
        cc.compile("LABEL_LINESPACE + 5. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT").unwrap(),
        expr::load_var("w"),
        cc.compile(
            "LABEL_LINESPACE + 5. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT + CONTENT_OUTLINE_SIZE",
        )
        .unwrap(),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_button("contacts_tab_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 2).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    let code = cc.compile("w / 2").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();

    let (slot, recvr) = Slot::new("contactsbtn_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let contact_vis = contact_is_visible.clone();
    let channel_vis = channel_is_visible.clone();
    let redraw = app.redraw_trigger.clone();
    let content_tab = content.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("contacts_click"));

            unfocus_editors(&content_tab).await;

            channel_vis.set(atom, false);
            contact_vis.set(atom, true);

            let netstatus_layer =
                sg_root.lookup_node("/window/content/chat/netstatus_layer").unwrap();
            netstatus_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();

            debug!("contacts btn click - switching to contacts");
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("contacts_tab_icon");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CONTACTS_TAB_ICON_X).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE / 2. + 4.).unwrap();
    prop.set_default_f32(2, CONTACTS_ICON_SCALE).unwrap();
    prop.set_default_f32(3, CONTACTS_ICON_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let shape = shape::create_contacts_icon(COLOR_MINT).scaled(CONTACTS_ICON_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_text("contacts_tab_text");
    let prop = node.get_property("rect").unwrap();
    #[cfg(any(target_os = "android", feature = "emulate-android"))]
    {
        prop.set_default_f32(0, CONTACTS_TAB_LABEL_X).unwrap();
        prop.set_default_f32(1, CONTENT_MARGIN * 1.4).unwrap();
        prop.set_default_f32(2, 200.).unwrap();
        prop.set_default_f32(3, 40.).unwrap();
    }
    #[cfg(not(any(target_os = "android", feature = "emulate-android")))]
    {
        prop.set_default_f32(0, CONTACTS_TAB_LABEL_X).unwrap();
        prop.set_default_f32(1, CONTENT_MARGIN * 1.15).unwrap();
        prop.set_default_f32(2, 200.).unwrap();
        prop.set_default_f32(3, 40.).unwrap();
    }
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-contacts-title").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[COLOR_MINT[0], COLOR_MINT[1], COLOR_MINT[2], COLOR_MINT[3]])
        .unwrap();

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
    content_area.link(node);

    let node = create_button("channels_tab_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 2).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    let code = cc.compile("w").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, LABEL_LINESPACE).unwrap();

    let (slot, recvr) = Slot::new("channelsbtn_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let contact_vis = contact_is_visible.clone();
    let channel_vis = channel_is_visible.clone();
    let redraw = app.redraw_trigger.clone();
    let content_tab = content.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("channels_click"));

            unfocus_editors(&content_tab).await;

            contact_vis.set(atom, false);
            channel_vis.set(atom, true);

            let netstatus_layer =
                sg_root.lookup_node("/window/content/chat/netstatus_layer").unwrap();
            netstatus_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();

            debug!("channels btn click - switching to channels");
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("channels_tab_icon");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w / 2 + CHANNELS_TAB_ICON_X").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE / 2. + 3.).unwrap();
    prop.set_default_f32(2, CHANNELS_ICON_SCALE).unwrap();
    prop.set_default_f32(3, CHANNELS_ICON_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let shape = shape::create_channels_icon(COLOR_INACTIVE).scaled(CHANNELS_ICON_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_text("channels_tab_text");
    let prop = node.get_property("rect").unwrap();
    #[cfg(any(target_os = "android", feature = "emulate-android"))]
    {
        let code = cc.compile("w / 2 + CHANNELS_TAB_LABEL_X").unwrap();
        prop.set_default_expr(0, code).unwrap();
        prop.set_default_f32(1, CONTENT_MARGIN * 1.4).unwrap();
        let code = cc.compile("w").unwrap();
        prop.set_default_expr(2, code).unwrap();
        prop.set_default_f32(3, 40.).unwrap();
    }
    #[cfg(not(any(target_os = "android", feature = "emulate-android")))]
    {
        let code = cc.compile("w / 2 + CHANNELS_TAB_LABEL_X").unwrap();
        prop.set_default_expr(0, code).unwrap();
        prop.set_default_f32(1, CONTENT_MARGIN * 1.15).unwrap();
        let code = cc.compile("w").unwrap();
        prop.set_default_expr(2, code).unwrap();
        prop.set_default_f32(3, 40.).unwrap();
    }
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, LABEL_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-channels-title").unwrap();
    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[
        COLOR_INACTIVE[0],
        COLOR_INACTIVE[1],
        COLOR_INACTIVE[2],
        COLOR_INACTIVE[3],
    ])
    .unwrap();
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
    content_area.link(node);

    // "YOUR PUBLIC KEY" label
    let node = create_text("pubkey_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 6. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 6).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, PUBKEY_LABEL_FONTSIZE).unwrap();
    node.get_property("lineheight").unwrap().set_default_f32(0, PUBKEY_LABEL_LINEHEIGHT).unwrap();
    node.set_property_str(atom, Role::App, "text", "menu-your-public-key").unwrap();
    // Generic text token; scifi theme recolours it
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "text_color").unwrap();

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
    content_area.link(node);

    let node = create_layer("pubkey_layer");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    let code = cc.compile("LABEL_LINESPACE + 7. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD - COPY_BTN_SIZE").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 6).unwrap();
    let pubkey_layer =
        node.setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(pubkey_layer.clone());

    let node = create_text("pubkey_text");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    let code = cc.compile("0.5 * CHATEDIT_HEIGHT - PUBKEY_FONTSIZE / 2.").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, PUBKEY_FONTSIZE * 1.2).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, PUBKEY_FONTSIZE).unwrap();
    node.set_property_bool(atom, Role::App, "use_i18n", false).unwrap();
    // Neutral token baseline (minimal); scifi overrides with its own
    // readout green — see `theme::scifi`.
    wire_color(&node, "text_color", &theme, "text_color").unwrap();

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
    let pubkey_text = node.clone();
    pubkey_layer.link(node);

    // Update the pubkey text when the contacts screen is shown
    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let contact_vis = contact_is_visible.clone();
    let contact_vis_sub = contact_vis.prop().subscribe_modify();
    let listen_vis = app.ex.spawn(async move {
        while let Ok(_) = contact_vis_sub.receive().await {
            if !contact_vis.get() {
                continue;
            }
            if let Some(darkirc) = sg_root.lookup_node("/plugin/darkirc") {
                let key = darkirc.get_property("dm_public").unwrap().get_str(0).unwrap();
                let atom = &mut redraw.make_guard(gfxtag!("contacts pubkey refresh"));
                pubkey_text.set_property_str(atom, Role::App, "text", &key).unwrap();
            }
        }
    });
    app.tasks.lock().push(listen_vis);

    let node = create_vector_art("pubkey_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 7. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 4).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 0.5],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("pubkey_outline");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 7. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 7).unwrap();
    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        [0.3, 0.3, 0.3, 1.],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("pubkey_copy_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - COPY_BTN_SIZE / 2.").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(
        1,
        LABEL_LINESPACE + 7. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT + COPY_BTN_SIZE / 2.,
    )
    .unwrap();
    prop.set_default_f32(2, COPY_BTN_SIZE).unwrap();
    prop.set_default_f32(3, COPY_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 8).unwrap();

    let shape = shape::create_copy(COLOR_CYAN).scaled(COPY_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    // Copy our public key to the clipboard
    let node = create_button("pubkey_copy_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - COPY_BTN_SIZE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 7. * CHATEDIT_PAD + 3. * CHATEDIT_HEIGHT).unwrap();
    prop.set_default_f32(2, COPY_BTN_SIZE).unwrap();
    prop.set_default_f32(3, COPY_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 9).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 5).unwrap();

    let (slot, recvr) = Slot::new("pubkey_copy_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            debug!(target: "app::menu", "pubkey copy button clicked");
            if let Some(darkirc) = sg_root.lookup_node("/plugin/darkirc") {
                let key = darkirc.get_property("dm_public").unwrap().get_str(0).unwrap();
                clipboard::set(&key);
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_singleline_edit("nick_edit");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_bool(atom, Role::App, "is_focused", false).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + CHATEDIT_PAD).unwrap();
    let code = cc.compile("parent_w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();

    let prop = node.get_property("padding").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, TEXTBAR_BASELINE / 2.).unwrap();
    prop.set_default_f32(3, 15.).unwrap();

    node.get_property("baseline").unwrap().set_default_f32(0, TEXTBAR_BASELINE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, EDIT_FONTSIZE).unwrap();

    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 1., 1., 1.]).unwrap();
    let prop = node.get_property("text_hi_color").unwrap();
    prop.set_default_f32_multi(&[0.44, 0.96, 1., 1.]).unwrap();
    let prop = node.get_property("text_cmd_color").unwrap();
    prop.set_default_f32_multi(&[0.64, 1., 0.83, 1.]).unwrap();
    let prop = node.get_property("cursor_color").unwrap();
    prop.set_default_f32_multi(&[0.816, 0.627, 1., 1.]).unwrap();
    node.set_property_f32(atom, Role::App, "cursor_ascent", CHATEDIT_CURSOR_ASCENT).unwrap();
    node.set_property_f32(atom, Role::App, "cursor_descent", CHATEDIT_CURSOR_DESCENT).unwrap();
    node.set_property_f32(atom, Role::App, "select_ascent", CHATEDIT_SELECT_ASCENT).unwrap();
    node.set_property_f32(atom, Role::App, "select_descent", CHATEDIT_SELECT_DESCENT).unwrap();
    node.set_property_f32(atom, Role::App, "handle_descent", CHATEDIT_HANDLE_DESCENT).unwrap();
    node.get_property("action_padding").unwrap().set_default_f32(0, ACTION_PADDING).unwrap();
    node.get_property("action_spacing").unwrap().set_default_f32(0, ACTION_SPACING).unwrap();
    let prop = node.get_property("cmd_bg_color").unwrap();
    prop.set_default_f32_multi(&[0.027, 0.039, 0.039, 0.6]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 5).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 2).unwrap();
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();

    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "hi_bg_color", &theme, "edit.hi_bg_color").unwrap();
    wire_color(&node, "action_fg_color", &theme, "edit.action_fg_color").unwrap();
    wire_color(&node, "action_bg_color", &theme, "edit.action_bg_color").unwrap();

    node.set_property_str(atom, Role::App, "placeholder_text", "menu-name-placeholder").unwrap();
    let prop = node.get_property("placeholder_color").unwrap();
    prop.set_default_f32_multi(&[
        COLOR_MINT_OP[0],
        COLOR_MINT_OP[1],
        COLOR_MINT_OP[2],
        COLOR_MINT_OP[3],
    ])
    .unwrap();

    let node = node
        .setup(|me| {
            BaseEdit::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
                BaseEditType::SingleLine,
                app.ex.clone(),
            )
        })
        .await;
    let nickedit_node = node.clone();
    content_area.link(node);

    let node = create_vector_art("nick_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + CHATEDIT_PAD).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 4).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 0.5],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("nick_outline");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + CHATEDIT_PAD).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 7).unwrap();
    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        [0.3, 0.3, 0.3, 1.],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_singleline_edit("secret_edit");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_bool(atom, Role::App, "is_focused", false).unwrap();

    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("parent_w - 2 * CHATEDIT_PAD - COPY_BTN_SIZE").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();

    let prop = node.get_property("padding").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, TEXTBAR_BASELINE / 2.).unwrap();
    prop.set_default_f32(3, 15.).unwrap();
    node.get_property("baseline").unwrap().set_default_f32(0, TEXTBAR_BASELINE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, EDIT_FONTSIZE).unwrap();

    let prop = node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 1., 1., 1.]).unwrap();
    let prop = node.get_property("text_hi_color").unwrap();
    prop.set_default_f32_multi(&[0.44, 0.96, 1., 1.]).unwrap();
    let prop = node.get_property("text_cmd_color").unwrap();
    prop.set_default_f32_multi(&[0.64, 1., 0.83, 1.]).unwrap();
    let prop = node.get_property("cursor_color").unwrap();
    prop.set_default_f32_multi(&[0.816, 0.627, 1., 1.]).unwrap();
    node.set_property_f32(atom, Role::App, "cursor_ascent", CHATEDIT_CURSOR_ASCENT).unwrap();
    node.set_property_f32(atom, Role::App, "cursor_descent", CHATEDIT_CURSOR_DESCENT).unwrap();
    node.set_property_f32(atom, Role::App, "select_ascent", CHATEDIT_SELECT_ASCENT).unwrap();
    node.set_property_f32(atom, Role::App, "select_descent", CHATEDIT_SELECT_DESCENT).unwrap();
    node.set_property_f32(atom, Role::App, "handle_descent", CHATEDIT_HANDLE_DESCENT).unwrap();
    node.get_property("action_padding").unwrap().set_default_f32(0, ACTION_PADDING).unwrap();
    node.get_property("action_spacing").unwrap().set_default_f32(0, ACTION_SPACING).unwrap();
    let prop = node.get_property("cmd_bg_color").unwrap();
    prop.set_default_f32_multi(&[0., 0.30, 0.25, 1.]).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 6).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 3).unwrap();
    //node.set_property_bool(atom, Role::App, "debug", true).unwrap();

    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "hi_bg_color", &theme, "edit.hi_bg_color").unwrap();
    wire_color(&node, "action_fg_color", &theme, "edit.action_fg_color").unwrap();
    wire_color(&node, "action_bg_color", &theme, "edit.action_bg_color").unwrap();

    node.set_property_str(atom, Role::App, "placeholder_text", "menu-key-placeholder").unwrap();
    let prop = node.get_property("placeholder_color").unwrap();
    prop.set_default_f32_multi(&[
        COLOR_MINT_OP[0],
        COLOR_MINT_OP[1],
        COLOR_MINT_OP[2],
        COLOR_MINT_OP[3],
    ])
    .unwrap();

    let node = node
        .setup(|me| {
            BaseEdit::new(
                me,
                window_scale.clone(),
                app.renderer.clone(),
                i18n_fish.clone(),
                app.redraw_trigger.clone(),
                BaseEditType::SingleLine,
                app.ex.clone(),
            )
        })
        .await;
    let secedit_node = node.clone();
    content_area.link(node);

    let node = create_vector_art("secret_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 4).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 0.5],
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("secret_outline");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, CHATEDIT_PAD).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * CHATEDIT_PAD").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 7).unwrap();

    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        [0.3, 0.3, 0.3, 1.],
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_vector_art("receive_copy_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - COPY_BTN_SIZE / 2.").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_f32(
        atom,
        Role::App,
        1,
        LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT + COPY_BTN_SIZE / 2.,
    )
    .unwrap();
    prop.set_default_f32(2, COPY_BTN_SIZE).unwrap();
    prop.set_default_f32(3, COPY_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 8).unwrap();

    let shape = shape::create_paste(COLOR_CYAN).scaled(COPY_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    // Clickable overlay: paste clipboard contents into the KEY field.
    let node = create_button("receive_copy_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - COPY_BTN_SIZE").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT).unwrap();
    prop.set_default_f32(2, COPY_BTN_SIZE).unwrap();
    prop.set_default_f32(3, COPY_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 9).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 5).unwrap();

    let (slot, recvr) = Slot::new("receive_copy_clicked");
    node.register("click", slot).unwrap();
    let secedit_node2 = secedit_node.clone();
    let redraw_clone = app.redraw_trigger.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            debug!(target: "app::menu", "secret paste button clicked");
            match clipboard::get() {
                Some(clipboard_text) => {
                    let atom = &mut redraw_clone.make_guard(gfxtag!("secret paste"));
                    secedit_node2
                        .set_property_str(atom, Role::App, "text", clipboard_text)
                        .unwrap();
                }
                None => warn!(target: "app::menu", "clipboard::get() returned None (empty or unsupported on this platform)"),
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_button("add_contact_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - 150").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_f32(
        atom,
        Role::App,
        1,
        LABEL_LINESPACE + 2. * CHATEDIT_PAD + CHATEDIT_HEIGHT + CHATEDIT_HEIGHT + 10.,
    )
    .unwrap();
    prop.set_default_f32(2, 150.).unwrap();
    prop.set_default_f32(3, 50.).unwrap();

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    // Add-contact button
    let label_node = create_text("add_contact");
    let prop = label_node.get_property("rect").unwrap();
    prop.set_default_f32(0, BTN_PAD_X).unwrap();
    prop.set_default_f32(1, BTN_TEXT_Y).unwrap();
    prop.set_default_expr(2, cc.compile("avail_w").unwrap()).unwrap();
    prop.add_depend(Role::App, &content_area_rect_prop, 2, "avail_w");
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();
    label_node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    label_node.get_property("font_size").unwrap().set_default_f32(0, BTN_FONTSIZE).unwrap();
    label_node.set_property_str(atom, Role::App, "text", "menu-add-contact").unwrap();
    let prop = label_node.get_property("text_color").unwrap();
    // The add buttons start greyed out until name and key are valid
    prop.set_default_f32_multi(&[
        COLOR_INACTIVE[0],
        COLOR_INACTIVE[1],
        COLOR_INACTIVE[2],
        COLOR_INACTIVE[3],
    ])
    .unwrap();
    let addcontact_label_w_prop = label_node.get_property("content_size").unwrap();

    let node = create_layer("addcontact_btn_layer");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - CHATEDIT_PAD - (add_label_w + 2. * BTN_PAD_X)").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.add_depend(Role::App, &addcontact_label_w_prop, 0, "add_label_w");
    let code = cc.compile("LABEL_LINESPACE + 3. * CHATEDIT_PAD + 2. * CHATEDIT_HEIGHT").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("add_label_w + 2. * BTN_PAD_X").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT * 0.95).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let editlayer_node =
        node.setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(editlayer_node.clone());

    let node = create_vector_art("btns_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_CYAN,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    editlayer_node.link(node.clone());
    let btns_bg = node;

    // Grey outline for the invalid state
    let node = create_vector_art("btns_bg_grey");
    let prop = node.get_property("rect").unwrap();
    prop.set_f32(atom, Role::App, 0, 0.).unwrap();
    prop.set_f32(atom, Role::App, 1, 0.).unwrap();
    prop.set_expr(atom, Role::App, 2, expr::load_var("w")).unwrap();
    prop.set_expr(atom, Role::App, 3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();

    let mut shape = VectorShape::new();
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        CONTENT_OUTLINE_SIZE,
        COLOR_INACTIVE,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    editlayer_node.link(node.clone());
    let btns_bg_grey = node;

    let node = create_button("addcontact_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, CHATEDIT_HEIGHT).unwrap();

    let (slot, addcontact_recvr) = Slot::new("add_contact_clicked_handler");
    node.register("click", slot).unwrap();

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    editlayer_node.link(node);

    let node = label_node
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
    editlayer_node.link(node.clone());
    let addcontact_label = node;

    // Grey the button out until name and key are valid
    setup_add_button_validity(
        app,
        &nickedit_node,
        &secedit_node,
        addcontact_label,
        btns_bg,
        btns_bg_grey,
        "addcontact_valid",
        false,
    );

    // Create cancel/done edit buttons at bottom of screen
    let btns =
        edit_buttons::create_edit_buttons(app, content.clone(), &window_scale, i18n_fish).await;

    let node = create_vector_art("contact_menu_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 8. * CHATEDIT_PAD + 4. * CHATEDIT_HEIGHT).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let code =
        cc.compile("h - (LABEL_LINESPACE + 8. * CHATEDIT_PAD + 4. * CHATEDIT_HEIGHT)").unwrap();
    prop.set_default_expr(3, code).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        cc.compile("h - MENU_FADE").unwrap(),
        [0., 0., 0., 0.5],
    );
    shape.add_smooth_vertical_gradient(
        expr::const_f32(0.),
        cc.compile("h - MENU_FADE").unwrap(),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0., 0., 0.5],
        [0., 0., 0., 0.],
        8,
        1.,
    );

    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    content_area.link(node);

    let node = create_menu("contact_menu");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, LABEL_LINESPACE + 8. * CHATEDIT_PAD + 4. * CHATEDIT_HEIGHT).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let code =
        cc.compile("h - (LABEL_LINESPACE + 8. * CHATEDIT_PAD + 4. * CHATEDIT_HEIGHT)").unwrap();
    prop.set_default_expr(3, code).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    let theme = app.sg_root.lookup_node("/theme").unwrap();
    let prop = node.get_property("bg_color").unwrap();
    prop.set_default_f32_multi(&[0., 0., 0., 0.]).unwrap();
    wire_color(&node, "text_color", &theme, "text_color").unwrap();
    wire_color(&node, "role1_color", &theme, "menu.role1_color").unwrap();
    wire_color(&node, "role2_color", &theme, "menu.role2_color").unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, LIST_FONTSIZE).unwrap();
    node.get_property("sep_size").unwrap().set_default_f32(0, MENU_SEP_SIZE).unwrap();

    // text_color follows the shared token via the wiring above; the
    // separator keeps its exact shipped default (grey, translucent).
    let prop = node.get_property("sep_color").unwrap();
    prop.set_default_f32_multi(&[0.4, 0.4, 0.4, 0.4]).unwrap();

    let prop = node.get_property("padding").unwrap();
    prop.set_default_f32(0, LABEL_X).unwrap();
    prop.set_default_f32(1, CHANNEL_ITEM_HEIGHT / 2.).unwrap();
    node.get_property("handle_padding").unwrap().set_default_f32(0, MENU_HANDLE_PAD).unwrap();
    node.set_property_f32(atom, Role::App, "fade_zone", MENU_FADE).unwrap();

    let prop = node.get_property("items").unwrap();
    let mut contact_names: Vec<String> = vec![];
    for contact in app_db.contacts().await.unwrap() {
        contact_names.push(format!("@{}", contact.name));
    }
    contact_names.sort();
    for contact_name in contact_names {
        prop.push_str(atom, Role::App, &contact_name).unwrap();
    }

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
    content_area.link(menu_node.clone());

    // Connect cancel/done buttons and edit_active signal
    btns.connect_edit_handlers(app, &menu_node, None);

    // "add contact" button handler: persist the contact and notify the plugin
    let app_db2 = app_db.clone();
    let menu_prop2 = menu_node.get_property("items").unwrap();
    let redraw2 = app.redraw_trigger.clone();
    let sg_root2 = app.sg_root.clone();
    let contact_vis2 = contact_is_visible.clone();
    let name_prop = nickedit_node.get_property("text").unwrap();
    let public_prop = secedit_node.get_property("text").unwrap();

    let save_contact = app.ex.spawn(async move {
        while let Ok(_) = addcontact_recvr.recv().await {
            let name = name_prop.get_str(0).unwrap();
            let public_str = public_prop.get_str(0).unwrap();

            if name.is_empty() {
                w!("Attempted to add contact with empty name");
                continue;
            }
            let name = name.trim_start_matches('@').to_string();
            if name.contains('#') || name.chars().any(char::is_whitespace) {
                w!("Invalid contact name: {name}");
                continue;
            }

            if !valid_key(&public_str) {
                w!("Invalid contact public key: expected a 32-byte key in base58");
                continue;
            }
            let public_bytes = bs58::decode(&public_str).into_vec().unwrap();
            let mut public = [0u8; 32];
            public.copy_from_slice(&public_bytes);

            let contact = Contact { name: name.clone(), public };
            app_db2.contact_insert(&contact).await.unwrap();

            let contact_name = format!("@{}", name);
            let atom = &mut redraw2.make_guard(gfxtag!("add_contact"));
            menu_prop2.push_str(atom, Role::App, &contact_name).unwrap();
            i!("Successfully saved contact: {}", contact_name);

            // Clear the inputs
            name_prop.set_str(atom, Role::App, 0, "").unwrap();
            public_prop.set_str(atom, Role::App, 0, "").unwrap();

            join_and_open_chat(&sg_root2, &contact_name, &contact_vis2, &redraw2).await;
        }
    });
    app.tasks.lock().push(save_contact);

    let contact_vis3 = contact_is_visible.clone();
    let vis_sub = contact_vis3.prop().subscribe_modify();
    let nickedit3 = nickedit_node.clone();
    let secedit3 = secedit_node.clone();
    let redraw3 = app.redraw_trigger.clone();
    let listen_reset = app.ex.spawn(async move {
        while let Ok(_) = vis_sub.receive().await {
            let visible = contact_vis3.get();

            let atom = &mut redraw3.make_guard(gfxtag!("contacts visibility"));
            nickedit3.set_property_bool(atom, Role::App, "is_active", visible).unwrap();
            secedit3.set_property_bool(atom, Role::App, "is_active", visible).unwrap();

            if !visible {
                nickedit3.call_method("unfocus", vec![]).await.unwrap();
                secedit3.call_method("unfocus", vec![]).await.unwrap();
            }
        }
    });
    app.tasks.lock().push(listen_reset);

    // Selecting a contact opens (creating if needed) its DM chat layer
    let (slot, recvr) = Slot::new("contact_selected");
    menu_node.register("select", slot).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw2 = app.redraw_trigger.clone();
    let contact_vis = contact_is_visible.clone();

    let listen_select = app.ex.spawn(async move {
        while let Ok(data) = recvr.recv().await {
            let contact: String = deserialize(&data).unwrap();
            i!("Selected contact: {contact}");

            join_and_open_chat(&sg_root, &contact, &contact_vis, &redraw2).await;
        }
    });
    app.tasks.lock().push(listen_select);

    // Persist deleted items
    let (edit_done_slot, edit_done_recvr) = Slot::new("contact_edit_done");
    menu_node.register("edit_done", edit_done_slot).unwrap();

    let app_db2 = app_db.clone();
    let edit_sg_root = app.sg_root.clone();
    let edit_redraw = app.redraw_trigger.clone();
    let edit_done_listen = app.ex.spawn(async move {
        while let Ok(data) = edit_done_recvr.recv().await {
            let deleted_items: Vec<String> = deserialize(&data).unwrap();
            for item in &deleted_items {
                let name = item.trim_start_matches('@');
                app_db2.contact_remove(name).await.unwrap();
                i!("Removed contact: {item}");

                let joined: Vec<String> =
                    read_joined_channels().into_iter().filter(|c| c != item).collect();
                write_joined_channels(&joined);

                // Persist deleted items
                let atom = &mut edit_redraw.make_guard(gfxtag!("contact_edit_done"));
                let main_menu =
                    edit_sg_root.lookup_node("/window/content/chat/menu_layer/main_menu").unwrap();
                let items_prop = main_menu.get_property("items").unwrap();
                items_prop.remove_str_item(atom, Role::App, item);
            }
        }
    });
    app.tasks.lock().push(edit_done_listen);

    // Only one input field may be focused (caret visible)
    edit_switch(&mut app.tasks.lock(), &[nickedit_node, secedit_node], app.ex.clone());

    content
}
