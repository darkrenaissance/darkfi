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

use std::sync::Arc;

use darkfi::util::parse::decode_base10;
use darkfi_serial::Encodable;

use crate::{
    app::{
        node::{
            create_decimal_edit, create_layer, create_singleline_edit, create_text,
            create_vector_art,
        },
        App,
    },
    expr,
    gfx::gfxtag,
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, PropertyRect, Role},
    scene::{SceneNodePtr, Slot},
    theme::{wire_color, wire_shape},
    ui::{BaseEdit, BaseEditType, Layer, Text, VectorArt, VectorShape},
    util::i18n::I18nBabelFish,
};

use super::{data::*, util::*};

pub async fn make(
    app: &App,
    wallet_layer: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    window_scale: PropertyFloat32,
    send_tx_data: Arc<std::sync::Mutex<SendTxData>>,
) -> SceneNodePtr {
    let atom = &mut PropertyAtomicGuard::none();

    let mut cc = expr::Compiler::new();
    cc.add_const_f32("HEADER_HEIGHT", HEADER_HEIGHT);
    cc.add_const_f32("BUTTON_HEIGHT", BUTTON_HEIGHT);
    cc.add_const_f32("BUTTON_FONTSIZE", BUTTON_FONTSIZE);
    cc.add_const_f32("AMOUNT_FONTSIZE", AMOUNT_FONTSIZE);
    cc.add_const_f32("BASE_FONTSIZE", BASE_FONTSIZE);
    cc.add_const_f32("HINT_FONTSIZE", HINT_FONTSIZE);
    cc.add_const_f32("PADDING_X", PADDING_X);
    cc.add_const_f32("PADDING_Y", PADDING_Y);
    cc.add_const_f32("RECIPIENT_INPUT_MARGIN", RECIPIENT_INPUT_MARGIN);
    cc.add_const_f32("RECIPIENT_INPUT_PADDING_X", RECIPIENT_INPUT_PADDING_X);

    // ============================================
    // Step 3: Amount layer
    // ============================================
    let send_step3_layer = create_layer("send_step3_layer");
    let prop = send_step3_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    send_step3_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    send_step3_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let send_step3_layer = send_step3_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(send_step3_layer.clone());
    create_back_shortcut(app, atom, &send_step3_layer).await;
    let step3_is_visible =
        PropertyBool::wrap(&send_step3_layer, Role::App, "is_visible", 0).unwrap();

    let mut y = 0.;

    y += HEADER_HEIGHT;

    create_title(
        app,
        atom,
        &send_step3_layer,
        &window_scale,
        i18n_fish,
        "send",
        "wallet-send-title",
        &mut y,
    )
    .await;

    // Selected token display (same layout as step2)
    let node = create_text("send_selected_token_symbol3");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    // Set initial token value from send_tx_data
    let token_symbol_text =
        send_tx_data.lock().unwrap().token_symbol.clone().unwrap_or_else(|| "".to_string());
    node.set_property_str(atom, Role::App, "text", &token_symbol_text).unwrap();
    // Class wiring: the selected token follows the shared wallet text token
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.text_color").unwrap();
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
    send_step3_layer.link(node);

    let node = create_text("send_selected_token_name3");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X + TOKEN_NAME_OFFSET).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    // Set initial token value from send_tx_data
    let token_name_text =
        send_tx_data.lock().unwrap().token_name.clone().unwrap_or_else(|| "".to_string());
    node.set_property_str(atom, Role::App, "text", &token_name_text).unwrap();
    // Class wiring: the token name follows the shared wallet text token
    wire_color(&node, "text_color", &theme, "wallet.text_color").unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let selected_token_text3 = node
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
    send_step3_layer.link(selected_token_text3.clone());

    y += PADDING_Y * 2. + BASE_FONTSIZE + 1.;

    create_separator(app, atom, &send_step3_layer, "send_token_separator3", &mut y, false).await;

    // Recipient display
    let node = create_text("send_recipient_label3");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, SUBTITLE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, SUBTITLE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-recipient-label").unwrap();
    // Class wiring: the recipient label follows the shared wallet label token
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
    send_step3_layer.link(node);

    y += PADDING_Y * 2. + SUBTITLE_FONTSIZE + 1.;

    create_separator(app, atom, &send_step3_layer, "recipient_separator", &mut y, true).await;

    // Recipient address value
    let node = create_text("send_recipient_value3");
    let addr_h_prop = node.get_property("content_size").unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    let code = cc.compile("w - PADDING_X * 2").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, SUBTITLE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, SUBTITLE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "").unwrap();
    node.set_property_enum(atom, Role::App, "overflow_wrap", "anywhere").unwrap();
    // Class wiring: the recipient address follows the wallet recipient token
    wire_color(&node, "text_color", &theme, "wallet.recipient_color").unwrap();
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
    send_step3_layer.link(node);

    // Recipient address background
    let addr_bg_node = create_vector_art("send_recipient_bg");
    let prop = addr_bg_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let code = cc.compile("PADDING_Y * 2 + addr_height + 1").unwrap();
    prop.set_default_expr(3, code).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    addr_bg_node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    // Class wiring: the box follows the shared address-box token.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&addr_bg_node, "shape", &theme, "wallet.addr_box_shape").unwrap();
    let addr_bg_node = addr_bg_node
        .setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    send_step3_layer.link(addr_bg_node);

    // Separator line
    let mut y_ = y.clone();
    let y2 = format!("{y} + (PADDING_Y * 2. + addr_height) + 1");
    let node = create_separator(
        app,
        atom,
        &send_step3_layer,
        "send_amount_label_separator",
        &mut y_,
        true,
    )
    .await;
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile(&y2).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");

    // Available balance text
    let available_balance_node = create_text("send_available_balance");
    let prop = available_balance_node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code =
        cc.compile("h - PADDING_X * 2 - BUTTON_HEIGHT - PADDING_Y - BASE_FONTSIZE - 1").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    available_balance_node
        .get_property("font_size")
        .unwrap()
        .set_default_f32(0, BASE_FONTSIZE)
        .unwrap();
    available_balance_node.set_property_str(atom, Role::App, "text", "").unwrap();
    // Class wiring: the available balance follows the shared wallet text token
    wire_color(&available_balance_node, "text_color", &theme, "wallet.text_color").unwrap();
    available_balance_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let available_balance_node = available_balance_node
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
    send_step3_layer.link(available_balance_node.clone());

    // Separator line below available balance
    create_separator_expr(
        app,
        atom,
        &send_step3_layer,
        "available_balance_separator",
        &mut cc,
        "h - PADDING_X * 2 - BUTTON_HEIGHT",
        false,
    )
    .await;

    // Amount wrapper layer
    let amount_y = format!("({y2}) + (h - ({y2}) - BUTTON_HEIGHT - PADDING_X * 2 - PADDING_Y - BASE_FONTSIZE - AMOUNT_FONTSIZE - 1) / 2");
    let amount_wrapper = create_layer("send_amount_wrapper");
    amount_wrapper.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let prop = amount_wrapper.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile(&amount_y).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    amount_wrapper.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let amount_wrapper = amount_wrapper
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    send_step3_layer.link(amount_wrapper.clone());

    // Error message text
    let error_node = create_text("error");
    let prop = error_node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code = cc.compile(format!("{amount_y} + AMOUNT_FONTSIZE + PADDING_Y")).unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - PADDING_X * 2").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, HINT_FONTSIZE).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    error_node.get_property("font_size").unwrap().set_default_f32(0, HINT_FONTSIZE).unwrap();
    error_node.set_property_str(atom, Role::App, "text", "").unwrap();
    error_node.set_property_enum(atom, Role::App, "overflow_wrap", "anywhere").unwrap();
    error_node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    let prop = error_node.get_property("text_color").unwrap();
    prop.set_default_f32_multi(&[1., 0.3, 0.3, 1.]).unwrap();
    error_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let error_node = error_node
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
    send_step3_layer.link(error_node.clone());

    // Amount input
    let input_node = create_decimal_edit("send_amount_input");
    input_node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = input_node.get_property("rect").unwrap();
    // Position at (0, 0) within wrapper - wrapper controls the position
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    cc.add_const_f32("AMOUNT_CHAR_WIDTH", AMOUNT_CHAR_WIDTH + 6.); // Initial width for "0"
    let code = cc.compile("AMOUNT_CHAR_WIDTH").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE).unwrap();
    input_node.get_property("font_size").unwrap().set_default_f32(0, AMOUNT_FONTSIZE).unwrap();
    input_node
        .get_property("action_font_size")
        .unwrap()
        .set_default_f32(0, RECIPIENT_INPUT_FONTSIZE)
        .unwrap();
    // Class wiring: the amount input follows the shared edit tokens
    wire_color(&input_node, "text_color", &theme, "edit.text_color").unwrap();
    wire_color(&input_node, "text_hi_color", &theme, "edit.text_hi_color").unwrap();
    wire_color(&input_node, "cursor_color", &theme, "edit.cursor_color").unwrap();
    wire_color(&input_node, "hi_bg_color", &theme, "edit.hi_bg_color").unwrap();
    wire_color(&input_node, "action_fg_color", &theme, "edit.action_fg_color").unwrap();
    wire_color(&input_node, "action_bg_color", &theme, "edit.action_bg_color").unwrap();
    input_node.set_property_f32(atom, Role::App, "cursor_ascent", 0.).unwrap();
    input_node.set_property_f32(atom, Role::App, "cursor_descent", AMOUNT_FONTSIZE * 1.3).unwrap();
    input_node.set_property_f32(atom, Role::App, "select_ascent", AMOUNT_FONTSIZE * 1.3).unwrap();
    input_node.set_property_f32(atom, Role::App, "select_descent", AMOUNT_FONTSIZE / 3.).unwrap();
    input_node.set_property_f32(atom, Role::App, "handle_descent", AMOUNT_FONTSIZE / 2.5).unwrap();
    input_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();

    input_node.set_property_str(atom, Role::App, "placeholder_text", "0").unwrap();
    let prop = input_node.get_property("placeholder_color").unwrap();
    prop.set_default_f32_multi(&[0.5, 0.5, 0.5, 1.]).unwrap();

    let input_node = input_node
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
    amount_wrapper.link(input_node.clone());

    // Token symbol node (displayed next to amount)
    // Singleline edit so that it has the exact same Y position as the amount input
    let token_symbol_node = create_singleline_edit("send_amount_token_symbol");
    token_symbol_node.set_property_bool(atom, Role::App, "is_active", false).unwrap();
    let prop = token_symbol_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE).unwrap();
    token_symbol_node
        .get_property("font_size")
        .unwrap()
        .set_default_f32(0, AMOUNT_FONTSIZE)
        .unwrap();
    // Class wiring: the amount token symbol follows the shared edit tokens
    wire_color(&token_symbol_node, "text_color", &theme, "edit.text_color").unwrap();
    wire_color(&token_symbol_node, "text_hi_color", &theme, "edit.text_hi_color").unwrap();
    wire_color(&token_symbol_node, "cursor_color", &theme, "edit.cursor_color").unwrap();
    wire_color(&token_symbol_node, "hi_bg_color", &theme, "edit.hi_bg_color").unwrap();
    wire_color(&token_symbol_node, "action_fg_color", &theme, "edit.action_fg_color").unwrap();
    wire_color(&token_symbol_node, "action_bg_color", &theme, "edit.action_bg_color").unwrap();
    token_symbol_node.set_property_f32(atom, Role::App, "cursor_ascent", 0.).unwrap();
    token_symbol_node
        .set_property_f32(atom, Role::App, "cursor_descent", AMOUNT_FONTSIZE * 1.3)
        .unwrap();
    token_symbol_node
        .set_property_f32(atom, Role::App, "select_ascent", AMOUNT_FONTSIZE * 1.3)
        .unwrap();
    token_symbol_node
        .set_property_f32(atom, Role::App, "select_descent", AMOUNT_FONTSIZE / 3.)
        .unwrap();
    token_symbol_node
        .set_property_f32(atom, Role::App, "handle_descent", AMOUNT_FONTSIZE / 2.5)
        .unwrap();
    token_symbol_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();

    let token_symbol_node = token_symbol_node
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
    amount_wrapper.link(token_symbol_node.clone());

    // Add amount button with states
    let (node, btn_layer_valid, btn_layer_inactive) = create_bottom_button_with_states(
        app,
        atom,
        &send_step3_layer,
        "send_add_amount_btn",
        &mut cc,
        "wallet-add-amount",
        "wallet-add-amount",
        &window_scale,
        i18n_fish,
        false, // Start with invalid (inactive) state
    )
    .await;

    // Amount input validation listener
    let amount_input2 = input_node.clone();
    let amount_wrapper2 = amount_wrapper.clone();
    let available_balance_node2 = available_balance_node.clone();
    let token_symbol_node2 = token_symbol_node.clone();
    let send_tx_data5 = send_tx_data.clone();
    let amount_text = amount_input2.get_property("text").unwrap();
    let amount_text_sub = amount_text.subscribe_modify();
    let redraw = app.redraw_trigger.clone();
    let sg_root = app.sg_root.clone();
    let btn_layer_valid_clone = btn_layer_valid.clone();
    let btn_layer_inactive_clone = btn_layer_inactive.clone();
    let i18n_fish2 = i18n_fish.clone();
    let listen_amount_text = app.ex.spawn(async move {
        while let Ok(_) = amount_text_sub.receive().await {
            let atom = &mut redraw.make_guard(gfxtag!("wallet amount input recv"));
            // Reset error message on amount change
            if let Some(error_node) =
                sg_root.lookup_node("/window/content/wallet/send_step3_layer/error")
            {
                error_node.set_property_str(atom, Role::App, "text", "").unwrap();
            }

            let amount = amount_input2.get_property_str("text").unwrap();

            let sanitized_amount = if amount.is_empty() {
                "0".to_string()
            } else {
                // Validate by parsing as f64, return "0" if invalid
                amount.parse::<f64>().map_or("0".to_string(), |_| amount.clone())
            };

            let (token_id, token_symbol) = {
                let data = send_tx_data5.lock().unwrap();
                (data.token_id, data.token_symbol.clone().unwrap_or_default())
            };
            if let Some(token_id) = token_id {
                let available_balance = update_amount_screen(
                    atom,
                    &sg_root,
                    &token_id,
                    &token_symbol,
                    &amount_wrapper2,
                    &amount_input2,
                    &token_symbol_node2,
                    Some(&available_balance_node2),
                    &i18n_fish2,
                    0.,
                )
                .await;
                let is_valid = if sanitized_amount == "0" {
                    false
                } else {
                    match decode_base10(&sanitized_amount, BALANCE_BASE10_DECIMALS, false) {
                        Ok(v) if v > 0 && v <= available_balance => true, // TODO: fees
                        _ => false,
                    }
                };

                // Cyan for valid, inactive for invalid: switch button state layers
                btn_layer_valid_clone
                    .set_property_bool(atom, Role::App, "is_visible", is_valid)
                    .unwrap();
                btn_layer_inactive_clone
                    .set_property_bool(atom, Role::App, "is_visible", !is_valid)
                    .unwrap();
            }
        }
    });
    app.tasks.lock().push(listen_amount_text);

    let redraw = app.redraw_trigger.clone();
    let amount_input2 = input_node.clone();
    let send_tx_data4 = send_tx_data.clone();
    let step3_is_visible2 = step3_is_visible.clone();
    let sg_root = app.sg_root.clone();
    let (slot, recvr) = Slot::new("send_add_amount_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("add amount button"));
            // Reset error message on button click
            if let Some(error_node) = sg_root.lookup_node("/window/content/wallet/send_step3_layer/error") {
                error_node.set_property_str(atom, Role::App, "text", "").unwrap();
            }

            let text = amount_input2.get_property_str("text").unwrap();
            // Use sanitized amount (empty text becomes "0")
            let sanitized_text = if text.is_empty() { "0".to_string() } else { text.clone() };
            let token_id = send_tx_data4.lock().unwrap().token_id.clone().unwrap();
            let available_balance = get_balance(&sg_root, &token_id).await;
            let is_valid = if sanitized_text.is_empty() {
                false
            } else {
                match decode_base10(&sanitized_text, BALANCE_BASE10_DECIMALS, false) {
                    Ok(v) if v > 0 && v <= available_balance => true,
                    _ => false,
                }
            };
            if is_valid {
                // Store the amount (use sanitized value)
                let mut data = send_tx_data4.lock().unwrap();
                data.amount = Some(sanitized_text.clone());
                data.tx_built = false;
                let token_symbol = data.token_symbol.clone().unwrap();
                let recipient_str = data.recipient_str.clone().unwrap();
                let amount = data.amount.clone().unwrap();
                let token_id = data.token_id;
                let recipient = data.recipient;

                // Update step4 display with transaction data
                if let Some(token_symbol_node) = sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_selected_token_symbol4") {
                    token_symbol_node.set_property_str(atom, Role::App, "text", &token_symbol).unwrap();
                }
                if let Some(amount_token_node) = sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_amount_wrapper4/send_amount_token_symbol4") {
                    amount_token_node.set_property_str(atom, Role::App, "text", &token_symbol).unwrap();
                }
                if let Some(recipient_node) = sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_recipient_value4") {
                    recipient_node.set_property_str(atom, Role::App, "text", format_address(&recipient_str)).unwrap();
                }
                if let Some(amount_node) = sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_amount_wrapper4/send_amount_text4") {
                    amount_node.set_property_str(atom, Role::App, "text", &amount).unwrap();
                }

                // Switch to step4 with the send button in "building tx..." state
                step3_is_visible2.set(atom, false);
                if let Some(step4) = sg_root.lookup_node("/window/content/wallet/send_step4_layer") {
                    step4.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
                }
                if let Some(send_layer_node) =
                    sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_btn_layer")
                {
                    send_layer_node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
                }
                if let Some(send_layer_inactive_node) =
                    sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_btn_layer_inactive")
                {
                    send_layer_inactive_node
                        .set_property_bool(atom, Role::App, "is_visible", true)
                        .unwrap();
                }

                // Build the transaction via DrkPlugin
                if let (Some(drk_node), Some(token_id), Some(recipient)) = (
                    sg_root.lookup_node("/plugin/drk"),
                    token_id,
                    recipient,
                ) {
                    let mut encoded_data = vec![];
                    amount.encode(&mut encoded_data).unwrap();
                    token_id.encode(&mut encoded_data).unwrap();
                    recipient.public_key().encode(&mut encoded_data).unwrap();

                    // Call build_tx - returns immediately, emits tx_built signal when done
                    let _ = smol::block_on(drk_node.call_method("build_tx", encoded_data));
                }
            }
        }
    });
    app.tasks.lock().push(listen_click);

    // Add listener for step3 visibility to focus/unfocus amount input
    let step3_is_visible_clone = step3_is_visible.clone();
    let redraw_clone = app.redraw_trigger.clone();
    let sg_root = app.sg_root.clone();
    let amount_wrapper_clone = amount_wrapper.clone();
    let input_node_clone = input_node.clone();
    let token_symbol_node_clone = token_symbol_node.clone();
    let available_balance_node_clone = available_balance_node.clone();
    let send_tx_data_clone = send_tx_data.clone();
    let i18n_fish3 = i18n_fish.clone();
    let step3_is_visible_sub = step3_is_visible.prop().subscribe_modify();
    let listen_step3_visible = app.ex.spawn(async move {
        while let Ok(_) = step3_is_visible_sub.receive().await {
            if step3_is_visible_clone.get() {
                loop {
                    // TODO: this waits for draw, there's probably a better way
                    darkfi::system::msleep(50).await;
                    let input_rect =
                        PropertyRect::wrap(&input_node_clone, Role::App, "rect").unwrap();
                    if input_rect.has_cached() {
                        break;
                    }
                }

                // Focus the amount input
                input_node_clone.call_method("focus", vec![]).await.unwrap();

                let (token_id, token_symbol) = {
                    let data = send_tx_data_clone.lock().unwrap();
                    (
                        data.token_id.clone(),
                        data.token_symbol.clone().unwrap_or_else(|| "".to_string()),
                    )
                };
                if let Some(token_id) = token_id {
                    if !token_symbol.is_empty() {
                        let atom = &mut redraw_clone
                            .make_guard(gfxtag!("update amount positions on visible"));
                        update_amount_screen(
                            atom,
                            &sg_root,
                            &token_id,
                            &token_symbol,
                            &amount_wrapper_clone,
                            &input_node_clone,
                            &token_symbol_node_clone,
                            Some(&available_balance_node_clone),
                            &i18n_fish3,
                            0.,
                        )
                        .await;
                    }
                }
            } else {
                // Unfocus when becoming hidden
                input_node_clone.call_method("unfocus", vec![]).await.unwrap();
            }
        }
    });
    app.tasks.lock().push(listen_step3_visible);

    send_step3_layer
}
