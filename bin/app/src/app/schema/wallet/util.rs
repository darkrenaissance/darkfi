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

use darkfi::util::parse::encode_base10;
use darkfi_money_contract::model::TokenId;
use darkfi_sdk::crypto::keypair::Address;
use darkfi_serial::Decodable;

use fluent::FluentArgs;
use futures::FutureExt;
use smol::channel::unbounded;

use crate::{
    app::{
        node::{create_button, create_layer, create_shortcut, create_text, create_vector_art},
        App,
    },
    expr::{self, Compiler},
    gfx::{gfxtag, Renderer},
    mesh::{Color, COLOR_CYAN, COLOR_TEAL},
    prop::{PropertyAtomicGuard, PropertyFloat32, Role},
    scene::{SceneNodePtr, Slot},
    text,
    theme::{wire_color, wire_shape},
    ui::{Button, Layer, RedrawTrigger, Shortcut, Text, VectorArt, VectorShape},
    util::i18n::I18nBabelFish,
};

use super::data::*;

/// Format an address for display: first 8 and last 8 chars, space-grouped
/// in pairs of 4, e.g. "abcd efgh...wxyz 1234".
pub fn format_address(addr: &str) -> String {
    let chars: Vec<char> = addr.chars().collect();
    if chars.len() <= 16 {
        return addr.to_string()
    }
    let group = |c: &[char]| -> String {
        let s: String = c.iter().collect();
        format!("{} {}", &s[..4], &s[4..])
    };
    let head = group(&chars[..8]);
    let tail = group(&chars[chars.len() - 8..]);
    format!("{head}...{tail}")
}

/// Trim surrounding whitespace and parse an address.
pub fn parse_address(text: &str) -> Option<(String, Address)> {
    let text = text.trim();
    text.parse::<Address>().ok().map(|addr| (text.to_string(), addr))
}

pub async fn get_balance(sg_root: &SceneNodePtr, token_id: &TokenId) -> u64 {
    let Some(drk_node) = sg_root.lookup_node("/plugin/drk") else { return 0 };
    let Ok(Some(response_data)) = drk_node.call_method("get_balances", vec![]).await else {
        return 0
    };
    let mut cur = std::io::Cursor::new(response_data);
    let Ok(balances) = Vec::<(String, TokenId, u64)>::decode(&mut cur) else { return 0 };

    balances
        .iter()
        .find(|(_, tid, _)| *tid == *token_id)
        .map(|(_, _, balance)| *balance)
        .unwrap_or(0)
}

/// Update positions for amount input wrapper and token symbol to center them together.
pub async fn update_amount_screen(
    atom: &mut PropertyAtomicGuard,
    sg_root: &SceneNodePtr,
    token_id: &TokenId,
    token_symbol: &str,
    amount_wrapper_node: &SceneNodePtr,
    amount_input_node: &SceneNodePtr,
    token_node: &SceneNodePtr,
    available_balance_node: Option<&SceneNodePtr>,
    i18n_fish: &I18nBabelFish,
    left_pad: f32,
) -> u64 {
    let mut cc = expr::Compiler::new();

    let amount_input_text = amount_input_node.get_property_str("text").unwrap();
    let display_text = if amount_input_text.is_empty() { "0" } else { &amount_input_text };
    let char_count = display_text.chars().count() as f32;
    let token_char_count = token_symbol.chars().count() as f32;

    let text_width = char_count * AMOUNT_CHAR_WIDTH + 6.;
    let token_width = token_char_count * AMOUNT_CHAR_WIDTH;
    let total_width = text_width + AMOUNT_TOKEN_SPACING + token_width;
    cc.add_const_f32("AMOUNT_TOTAL_WIDTH", total_width);
    cc.add_const_f32("AMOUNT_WIDTH", text_width);
    cc.add_const_f32("AMOUNT_TOKEN_SPACING", AMOUNT_TOKEN_SPACING);
    cc.add_const_f32("AMOUNT_FONTSIZE", AMOUNT_FONTSIZE);
    cc.add_const_f32("AMOUNT_LEFT_PAD", left_pad);

    let wrapper_rect = amount_wrapper_node.get_property("rect").unwrap();
    wrapper_rect
        .set_expr(
            atom,
            Role::App,
            0,
            cc.compile("(w - AMOUNT_TOTAL_WIDTH) / 2 - AMOUNT_LEFT_PAD").unwrap(),
        )
        .unwrap();

    let width_code = cc.compile("AMOUNT_WIDTH").unwrap();
    let amount_rect = amount_input_node.get_property("rect").unwrap();
    amount_rect.set_expr(atom, Role::App, 0, cc.compile("AMOUNT_LEFT_PAD").unwrap()).unwrap();
    amount_rect.set_expr(atom, Role::App, 2, width_code).unwrap();

    // Update token symbol position
    let token_rect = token_node.get_property("rect").unwrap();
    token_rect
        .set_expr(
            atom,
            Role::App,
            0,
            cc.compile("AMOUNT_LEFT_PAD + AMOUNT_TOKEN_SPACING + AMOUNT_WIDTH").unwrap(),
        )
        .unwrap();

    // Set available balance
    let balance = get_balance(sg_root, token_id).await;
    if let Some(available_balance_node) = available_balance_node {
        let available_balance = encode_base10(balance, BALANCE_BASE10_DECIMALS);
        let mut args = FluentArgs::new();
        args.set("amount", available_balance.clone());
        let text = i18n_fish
            .tr_with("wallet-available", &args)
            .unwrap_or_else(|| format!("{available_balance} available"));
        available_balance_node.set_property_str(atom, Role::App, "text", text).unwrap();
    }

    balance
}

/// Creates a back shortcut on a wallet subscreen layer. Pressing back
/// hides the layer and returns to the main wallet screen.
pub async fn create_back_shortcut(app: &App, atom: &mut PropertyAtomicGuard, layer: &SceneNodePtr) {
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
    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let layer_clone = layer.clone();
    let listen_back = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("wallet back shortcut"));
            layer_clone.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
            let main_layer = sg_root.lookup_node("/window/content/wallet/main_layer").unwrap();
            main_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
        }
    });
    app.tasks.lock().push(listen_back);

    let node = node.setup(|me| Shortcut::new(me)).await;
    layer.link(node);
}

/// Creates a title text node with separator line.
/// Returns the text node after setup, linked to the layer
pub async fn create_title(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    name: &str,
    text: &str,
    y: &mut f32,
) -> SceneNodePtr {
    // Background gradient
    let bg_node = create_vector_art(&format!("{}_bg", name));
    let prop = bg_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, *y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, (TITLE_PADDING * 2. + TITLE_FONTSIZE) / 2.).unwrap();
    bg_node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    // Class wiring: the bg follows the shared title token, so themes
    // restyle every title by writing the token once.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&bg_node, "shape", &theme, "wallet.title_shape").unwrap();
    let bg_node = bg_node
        .setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    layer.link(bg_node);

    // Title text
    let node = create_text(name);
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, *y + TITLE_PADDING).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, TITLE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, TITLE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", text).unwrap();
    // Class wiring: the title follows the shared wallet title token
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.title_color").unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_f32(atom, Role::App, "letter_spacing", TITLE_FONTSIZE * 0.11).unwrap();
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
    layer.link(node.clone());

    *y += TITLE_PADDING * 2. + TITLE_FONTSIZE + 1.;

    create_separator(app, atom, layer, &format!("{}_separator", name), y, false).await;
    node
}

/// Creates a subtitle text node with separator line (e.g., "Pick a token to send", "Recipient", "Address")
/// Returns the text node after setup, linked to the layer
pub async fn create_subtitle(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    name: &str,
    text: &str,
    y: &mut f32,
) -> SceneNodePtr {
    let node = create_text(name);
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, *y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, SUBTITLE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, SUBTITLE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", text).unwrap();
    // Class wiring: subtitles follow the shared wallet label token
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.label_color").unwrap();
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
    layer.link(node.clone());

    *y += PADDING_Y * 2. + SUBTITLE_FONTSIZE + 1.;

    node
}

/// Creates a background mesh below the shared header and its separator.
pub async fn create_bg_mesh(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
) {
    let node = create_vector_art(name);
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, HEADER_HEIGHT + 0.5).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let cc = Compiler::new();
    prop.set_default_expr(3, cc.compile(format!("h - {HEADER_HEIGHT} - 0.5")).unwrap()).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    let mut shape = VectorShape::new();
    shape.add_gradient_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [[0., 0., 0., 0.5], [0., 0., 0., 0.5], [0., 0., 0., 0.5], [0., 0., 0., 0.8]],
    );
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    layer.link(node);
}

/// Creates a separator line at the given y expression.
/// Returns the separator node after setup, linked to the layer
pub async fn create_separator_expr(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
    cc: &mut Compiler,
    y_expr: &str,
    dimmed: bool,
) -> SceneNodePtr {
    let sep_node = create_vector_art(name);
    let prop = sep_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile(y_expr).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, 1.).unwrap();
    sep_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: the shape follows the shared separator token, so
    // themes restyle every separator by writing the token once.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    let token = if dimmed { "separator_dim_shape" } else { "separator_shape" };
    wire_shape(&sep_node, "shape", &theme, token).unwrap();
    let sep_node = sep_node
        .setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    layer.link(sep_node.clone());
    sep_node
}

/// Creates a separator line at the current y position and increments y.
/// Returns the separator node after setup, linked to the layer
pub async fn create_separator(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
    y: &mut f32,
    dimmed: bool,
) -> SceneNodePtr {
    let sep_node = create_vector_art(name);
    let prop = sep_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, *y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, 1.).unwrap();
    sep_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: see `create_separator_expr`.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    let token = if dimmed { "separator_dim_shape" } else { "separator_shape" };
    wire_shape(&sep_node, "shape", &theme, token).unwrap();
    let sep_node = sep_node
        .setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    layer.link(sep_node.clone());

    *y += 1.;
    sep_node
}

/// Creates a bottom button with teal outline and click handler.
/// Returns the button node after setup, linked to the layer.
/// The caller can use the returned button node to add custom click handlers.
pub async fn create_bottom_button(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
    cc: &mut Compiler,
    label_text: Option<&str>,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
) -> SceneNodePtr {
    // Button container: parent-frame rect, button-local children.
    let btn_layer = create_layer(&format!("{name}_layer"));
    btn_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let prop = btn_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code = cc.compile("h - PADDING_X - BUTTON_HEIGHT").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - PADDING_X * 2.").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    btn_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let btn_layer = btn_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    layer.link(btn_layer.clone());

    // Bg outline
    let node = create_vector_art(&format!("{}_bg", name));
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    // Class wiring: see `create_bottom_button_state`.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&node, "shape", &theme, "wallet.btn_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    btn_layer.link(node);

    // Button label text (if provided)
    if let Some(text) = label_text {
        let label_node = create_text(&format!("{}_label", name));
        let prop = label_node.get_property("rect").unwrap();
        prop.set_default_f32(0, 0.).unwrap();
        let code = cc.compile("BUTTON_HEIGHT / 2 - BUTTON_FONTSIZE / 1.8").unwrap();
        prop.set_default_expr(1, code).unwrap();
        prop.set_default_expr(2, expr::load_var("w")).unwrap();
        prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
        label_node.get_property("font_size").unwrap().set_default_f32(0, BUTTON_FONTSIZE).unwrap();
        label_node.set_property_str(atom, Role::App, "text", text).unwrap();
        label_node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();

        // Class wiring: bottom-button labels follow the shared wallet accent token
        let theme = app.sg_root.lookup_node("/theme").unwrap();
        wire_color(&label_node, "text_color", &theme, "wallet.accent_color").unwrap();
        label_node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
        let label_node = label_node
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
        btn_layer.link(label_node);
    }

    // Button
    let node = create_button(name);
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    btn_layer.link(node.clone());
    node
}

/// Creates a bottom button with two states: valid (teal, active) and
/// invalid (inactive). Each state is a self-contained layer, so
/// switching state is just an `is_visible` toggle on the two layers.
/// Returns (button_node, valid_layer, inactive_layer).
pub async fn create_bottom_button_with_states(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
    cc: &mut Compiler,
    label_valid: &str,
    label_inactive: &str,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    initial_valid: bool,
) -> (SceneNodePtr, SceneNodePtr, SceneNodePtr) {
    let btn_layer = create_bottom_button_state(
        app,
        atom,
        layer,
        name,
        cc,
        label_valid,
        window_scale,
        i18n_fish,
        COLOR_CYAN,
        true,
        initial_valid,
        "",
    )
    .await;
    let inactive_layer = create_bottom_button_state(
        app,
        atom,
        layer,
        name,
        cc,
        label_inactive,
        window_scale,
        i18n_fish,
        [0.5, 0.5, 0.5, 1.],
        false,
        !initial_valid,
        "_inactive",
    )
    .await;

    let btn = btn_layer
        .lookup_node(&format!("/{name}"))
        .unwrap_or_else(|| panic!("bottom button node missing: {name}"));
    (btn, btn_layer, inactive_layer)
}

/// One state of a bottom button, wrapped in its own layer so callers can
/// switch states by toggling layer visibility. Node names get `suffix`
/// appended so both states can live under the same parent.
#[allow(clippy::too_many_arguments)]
async fn create_bottom_button_state(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    layer: &SceneNodePtr,
    name: &str,
    cc: &mut Compiler,
    label_text: &str,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    label_color: Color,
    is_active: bool,
    is_visible: bool,
    suffix: &str,
) -> SceneNodePtr {
    // Button container
    let btn_layer = create_layer(&format!("{name}_layer{suffix}"));
    btn_layer.set_property_bool(atom, Role::App, "is_visible", is_visible).unwrap();
    let prop = btn_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code = cc.compile("h - PADDING_X - BUTTON_HEIGHT").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - PADDING_X * 2.").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    btn_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let btn_layer = btn_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    layer.link(btn_layer.clone());

    // Bg outline
    let node = create_vector_art(&format!("{name}_bg{suffix}"));
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: the outline follows the shared button token, active
    // and inactive states on separate tokens (state switch is a layer
    // visibility toggle, so each state's bg stays on its own token).
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    let token = if is_active { "wallet.btn_shape" } else { "wallet.btn_inactive_shape" };
    wire_shape(&node, "shape", &theme, token).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    btn_layer.link(node);

    // Button label text
    let label_node = create_text(&format!("{name}_label{suffix}"));
    let prop = label_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, BUTTON_HEIGHT / 2. - BUTTON_FONTSIZE / 1.8).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    label_node.get_property("font_size").unwrap().set_default_f32(0, BUTTON_FONTSIZE).unwrap();
    label_node.set_property_str(atom, Role::App, "text", label_text).unwrap();
    label_node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();

    if is_active {
        let theme = app.sg_root.lookup_node("/theme").unwrap();
        wire_color(&label_node, "text_color", &theme, "wallet.accent_color").unwrap();
    } else {
        let prop = label_node.get_property("text_color").unwrap();
        prop.set_default_f32_multi(&label_color).unwrap();
    }
    label_node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let label_node = label_node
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
    btn_layer.link(label_node);

    // Button
    let btn = create_button(&format!("{name}{suffix}"));
    btn.set_property_bool(atom, Role::App, "is_active", is_active).unwrap();
    let prop = btn.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    let btn =
        btn.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    btn_layer.link(btn);

    btn_layer
}

/// Create tooltip component (with auto-hide)
pub async fn create_tooltip(
    name: &str,
    app: &App,
    parent_layer: &SceneNodePtr,
    text: &str,
    atom: &mut PropertyAtomicGuard,
    window_scale: PropertyFloat32,
    i18n_fish: &I18nBabelFish,
) -> (SceneNodePtr, f32) {
    let text_color = COLOR_CYAN;

    // Get actual text dimensions using make_layout
    let scale = window_scale.get();
    let layout = text::make_layout(text, text_color, HINT_FONTSIZE, 1.0, scale, None, &[]);
    let text_width = layout.width();
    let text_height = HINT_FONTSIZE * 1.2;

    let width = text_width + TOOLTIP_PADDING_X * 2.;
    let height = text_height + TOOLTIP_PADDING_Y * 2.;

    let mut cc = Compiler::new();
    cc.add_const_f32("TOOLTIP_WIDTH", width);
    cc.add_const_f32("TOOLTIP_HEIGHT", height);

    // Create tooltip layer
    let mut tooltip_layer = create_layer(name);
    let prop = tooltip_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, width).unwrap();
    prop.set_default_f32(3, height).unwrap();
    tooltip_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    tooltip_layer.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    tooltip_layer.add_method("show", vec![], None).unwrap();

    let tooltip_layer = tooltip_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    parent_layer.link(tooltip_layer.clone());

    // Create box
    let node = create_vector_art("bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    let code = cc.compile("TOOLTIP_WIDTH").unwrap();
    prop.set_default_expr(2, code).unwrap();
    let code = cc.compile("TOOLTIP_HEIGHT").unwrap();
    prop.set_default_expr(3, code).unwrap();

    // Class wiring: same button-outline class as the other buttons.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&node, "shape", &theme, "wallet.btn_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    tooltip_layer.link(node);

    // Create text
    let node = create_text("text");
    node.set_property_str(atom, Role::App, "text", text).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, TOOLTIP_PADDING_X).unwrap();
    prop.set_default_f32(1, TOOLTIP_PADDING_Y).unwrap();
    prop.set_default_f32(2, text_width).unwrap();
    prop.set_default_f32(3, text_height).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, HINT_FONTSIZE).unwrap();

    // Class wiring: tooltip text follows the shared wallet accent token.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.accent_color").unwrap();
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
    tooltip_layer.link(node);

    // Subscribe to show method for auto-hide behavior
    let show_method_sub = tooltip_layer.subscribe_method_call("show").unwrap();
    let tooltip_clone = tooltip_layer.clone();
    let redraw2 = app.redraw_trigger.clone();
    let (reset_sender, reset_receiver) = unbounded::<()>();

    app.tasks.lock().push(app.ex.spawn(async move {
        loop {
            // Wait for show() call
            let _ = show_method_sub.receive().await;

            // Show the tooltip
            let atom = &mut redraw2.make_guard(gfxtag!("tooltip show"));
            tooltip_clone.set_property_bool(atom, Role::App, "is_visible", true).unwrap();

            // Send reset signal to hide timer
            let _ = reset_sender.send(()).await;
        }
    }));

    // Hide timer task
    let tooltip2 = tooltip_layer.clone();
    let redraw2 = app.redraw_trigger.clone();
    app.tasks.lock().push(app.ex.spawn(async move {
        loop {
            // Wait for show signal
            let _ = reset_receiver.recv().await;

            // Sleep 2 seconds, but reset if we get another signal
            loop {
                futures::select! {
                    _ = darkfi::system::sleep(2).fuse() => {
                        // Timeout completed, hide and break
                        break;
                    }
                    _ = reset_receiver.recv().fuse() => {
                        // Got another show signal, restart timer
                        continue;
                    }
                }
            }

            // Hide the tooltip
            let atom = &mut redraw2.make_guard(gfxtag!("tooltip hide"));
            tooltip2.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
        }
    }));

    (tooltip_layer, width)
}
