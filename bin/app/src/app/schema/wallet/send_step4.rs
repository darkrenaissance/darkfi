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

use darkfi_serial::{Decodable, Encodable};
use parking_lot::Mutex as SyncMutex;

use crate::{
    app::{
        node::{create_layer, create_text, create_vector_art},
        App,
    },
    expr,
    gfx::gfxtag,
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, Role},
    scene::{SceneNodePtr, Slot},
    theme::{wire_color, wire_shape},
    ui::{Layer, Text, VectorArt, VectorShape},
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
    // Step 4: Confirmation layer content
    // ============================================
    let send_step4_layer = create_layer("send_step4_layer");
    let prop = send_step4_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    send_step4_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    send_step4_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let send_step4_layer = send_step4_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(send_step4_layer.clone());
    create_back_shortcut(app, atom, &send_step4_layer).await;
    let step4_is_visible =
        PropertyBool::wrap(&send_step4_layer, Role::App, "is_visible", 0).unwrap();

    let mut y = 0.;

    y += HEADER_HEIGHT;

    create_title(
        app,
        atom,
        &send_step4_layer,
        &window_scale,
        i18n_fish,
        "send",
        "wallet-send-title",
        &mut y,
    )
    .await;

    // Selected token display
    let node = create_text("send_selected_token_symbol4");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-token-label").unwrap();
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
    send_step4_layer.link(node);

    let node = create_text("send_selected_token_name4");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X + TOKEN_NAME_OFFSET).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "").unwrap();
    // Class wiring: the token name follows the shared wallet text token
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
    send_step4_layer.link(node);

    y += PADDING_Y * 2. + BASE_FONTSIZE + 1.;

    create_separator(app, atom, &send_step4_layer, "send_token_separator4", &mut y, false).await;

    // Recipient label
    let node = create_text("send_recipient_label4");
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
    send_step4_layer.link(node);

    y += PADDING_Y * 2. + SUBTITLE_FONTSIZE + 1.;

    create_separator(app, atom, &send_step4_layer, "recipient_separator", &mut y, true).await;

    // Recipient address value
    let recipient_addr_node = create_text("send_recipient_value4");
    let addr_h_prop = recipient_addr_node.get_property("content_size").unwrap();
    let prop = recipient_addr_node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    let code = cc.compile("w - PADDING_X * 2").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, SUBTITLE_FONTSIZE).unwrap();
    recipient_addr_node
        .get_property("font_size")
        .unwrap()
        .set_default_f32(0, SUBTITLE_FONTSIZE)
        .unwrap();
    recipient_addr_node.set_property_str(atom, Role::App, "text", "").unwrap();
    recipient_addr_node.set_property_enum(atom, Role::App, "overflow_wrap", "anywhere").unwrap();
    // Class wiring: the recipient address follows the wallet recipient token
    wire_color(&recipient_addr_node, "text_color", &theme, "wallet.recipient_color").unwrap();
    recipient_addr_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let recipient_addr_node = recipient_addr_node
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
    send_step4_layer.link(recipient_addr_node.clone());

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
    send_step4_layer.link(addr_bg_node);

    // Separator line
    let mut y_ = y.clone();
    let y2 = format!("{y} + (PADDING_Y * 2. + addr_height) + 1");
    let node = create_separator(
        app,
        atom,
        &send_step4_layer,
        "send_amount_label_separator4",
        &mut y_,
        true,
    )
    .await;
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile(&y2).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");

    // Amount display - same layout as step3's amount input
    // The wrapper is 2x the font height so the glow fits
    let amount_y = format!("({y2}) + (h - ({y2}) - BUTTON_HEIGHT - PADDING_X * 2 - PADDING_Y - BASE_FONTSIZE - AMOUNT_FONTSIZE - 1) / 2 - AMOUNT_FONTSIZE * 0.6");
    let amount_wrapper = create_layer("send_amount_wrapper4");
    amount_wrapper.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let prop = amount_wrapper.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile(&amount_y).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE * 2.).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    amount_wrapper.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let amount_wrapper = amount_wrapper
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    send_step4_layer.link(amount_wrapper.clone());

    // Amount text
    let amount_text_node = create_text("send_amount_text4");
    let prop = amount_text_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, AMOUNT_FONTSIZE / 2.).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE).unwrap();
    amount_text_node
        .get_property("font_size")
        .unwrap()
        .set_default_f32(0, AMOUNT_FONTSIZE)
        .unwrap();
    // Class wiring: the amount text follows the shared wallet value token
    wire_color(&amount_text_node, "text_color", &theme, "wallet.value_color").unwrap();
    amount_text_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    amount_text_node.set_property_str(atom, Role::App, "text", "0").unwrap();
    let amount_text_node = amount_text_node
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
    amount_wrapper.link(amount_text_node.clone());

    // Token symbol text node (displayed next to amount)
    let token_symbol_node = create_text("send_amount_token_symbol4");
    let prop = token_symbol_node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, AMOUNT_FONTSIZE / 2.).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, AMOUNT_FONTSIZE).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    token_symbol_node
        .get_property("font_size")
        .unwrap()
        .set_default_f32(0, AMOUNT_FONTSIZE)
        .unwrap();
    token_symbol_node.set_property_str(atom, Role::App, "text", "").unwrap();
    // Class wiring: the token symbol follows the shared wallet value token
    wire_color(&token_symbol_node, "text_color", &theme, "wallet.value_color").unwrap();
    token_symbol_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let token_symbol_node = token_symbol_node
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
    amount_wrapper.link(token_symbol_node.clone());

    // Transaction fee label
    let tx_fee_label_node = create_text("send_fee_label");
    let prop = tx_fee_label_node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code =
        cc.compile("h - PADDING_X * 2 - BUTTON_HEIGHT - PADDING_Y - BASE_FONTSIZE - 1").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    tx_fee_label_node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    tx_fee_label_node.set_property_str(atom, Role::App, "text", "wallet-tx-fee-label").unwrap();
    // Class wiring: the fee label follows the wallet fee label token. The
    // schema flips text_color alpha to 1 once the tx is built (see send.rs).
    wire_color(&tx_fee_label_node, "text_color", &theme, "wallet.fee_label_color").unwrap();
    tx_fee_label_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let tx_fee_label_node = tx_fee_label_node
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
    send_step4_layer.link(tx_fee_label_node.clone());

    // Transaction fee value
    let tx_fee_value_node = create_text("send_fee_value");
    let prop = tx_fee_value_node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    let code =
        cc.compile("h - PADDING_X * 2 - BUTTON_HEIGHT - PADDING_Y - BASE_FONTSIZE - 1").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - PADDING_X * 2").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    tx_fee_value_node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    tx_fee_value_node.set_property_str(atom, Role::App, "text", "0 DRK").unwrap();
    tx_fee_value_node.set_property_enum(atom, Role::App, "text_align", "end").unwrap();
    tx_fee_value_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: the fee value follows the wallet fee value token
    wire_color(&tx_fee_value_node, "text_color", &theme, "wallet.fee_value_color").unwrap();
    let tx_fee_value_node = tx_fee_value_node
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
    send_step4_layer.link(tx_fee_value_node.clone());

    // Separator line
    create_separator_expr(
        app,
        atom,
        &send_step4_layer,
        "tx_fee_separator",
        &mut cc,
        "h - PADDING_X * 2 - BUTTON_HEIGHT",
        false,
    )
    .await;

    // Send button (bottom button)
    let (node, send_btn_layer, _send_btn_layer_inactive) = create_bottom_button_with_states(
        app,
        atom,
        &send_step4_layer,
        "send_btn",
        &mut cc,
        "wallet-send-btn",
        "wallet-building-tx",
        &window_scale,
        i18n_fish,
        false,
    )
    .await;

    let redraw = app.redraw_trigger.clone();
    let sg_root = app.sg_root.clone();
    let step4_is_visible1 = step4_is_visible.clone();
    let send_tx_data_for_send = send_tx_data.clone();
    let (slot, recvr) = Slot::new("send_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("send button"));

            step4_is_visible1.set(atom, false);
            if let Some(tx_status) = sg_root.lookup_node("/window/content/wallet/tx_status_layer") {
                tx_status.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
            }

            // Broadcast
            let tx = send_tx_data_for_send.lock().unwrap().tx.clone();
            if let (Some(tx), Some(drk_node)) = (tx, sg_root.lookup_node("/plugin/drk")) {
                let mut encoded_data = vec![];
                tx.encode(&mut encoded_data).unwrap();
                if let Ok(Some(response_data)) =
                    drk_node.call_method("broadcast_tx", encoded_data).await
                {
                    let mut cur = std::io::Cursor::new(response_data);
                    if let Ok(tx_id) = String::decode(&mut cur) {
                        d!("Transaction broadcasted: {tx_id}");
                        let mut tx_id_data = vec![];
                        tx_id.encode(&mut tx_id_data).unwrap();
                        if let Ok(Some(data)) =
                            drk_node.call_method("get_tx_status", tx_id_data).await
                        {
                            let mut cur = std::io::Cursor::new(data);
                            if let Ok(confirmed) = bool::decode(&mut cur) {
                                if let Some(tx_status) =
                                    sg_root.lookup_node("/window/content/wallet/tx_status_layer")
                                {
                                    let status = if confirmed { "confirmed" } else { "confirming" };
                                    tx_status
                                        .set_property_enum(atom, Role::App, "tx_status", status)
                                        .unwrap();
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    app.tasks.lock().push(listen_click);

    // Add listener for step4 visibility to update amount positions
    let step4_is_visible_clone = step4_is_visible.clone();
    let redraw_clone = app.redraw_trigger.clone();
    let amount_wrapper_clone = amount_wrapper.clone();
    let amount_text_node_clone = amount_text_node.clone();
    let token_symbol_node_clone = token_symbol_node.clone();
    let send_tx_data_clone2 = send_tx_data.clone();
    let i18n_fish4 = i18n_fish.clone();
    let sg_root = app.sg_root.clone();
    let step4_is_visible_sub = step4_is_visible.prop().subscribe_modify();
    let listen_step4_visible = app.ex.spawn(async move {
        while let Ok(_) = step4_is_visible_sub.receive().await {
            if step4_is_visible_clone.get() {
                loop {
                    darkfi::system::msleep(50).await;
                    let text_rect =
                        crate::prop::PropertyRect::wrap(&amount_text_node_clone, Role::App, "rect")
                            .unwrap();
                    if text_rect.has_cached() {
                        break;
                    }
                }

                let atom = &mut redraw_clone.make_guard(gfxtag!("update step4 amount positions"));

                // Reset the tx status screen
                if let Some(tx_status_layer) =
                    sg_root.lookup_node("/window/content/wallet/tx_status_layer")
                {
                    tx_status_layer
                        .set_property_enum(atom, Role::App, "tx_status", "confirming")
                        .unwrap();
                    tx_status_layer.set_property_str(atom, Role::App, "tx_id", "").unwrap();
                }

                let data = send_tx_data_clone2.lock().unwrap().clone();

                let token_symbol = data.token_symbol.unwrap_or_else(|| "".to_string());
                let token_id = data.token_id.unwrap();

                // Update positions to center amount and token symbol
                update_amount_screen(
                    atom,
                    &sg_root,
                    &token_id,
                    &token_symbol,
                    &amount_wrapper_clone,
                    &amount_text_node_clone,
                    &token_symbol_node_clone,
                    None,
                    &i18n_fish4,
                    AMOUNT_FONTSIZE / 3.,
                )
                .await;

                if data.tx_built {
                    // Show transaction fee
                    if let Some(tx_fee_label) = sg_root
                        .lookup_node("/window/content/wallet/send_step4_layer/send_fee_label")
                    {
                        let prop = tx_fee_label.get_property("text_color").unwrap();
                        prop.set_f32(atom, Role::App, 3, 1.).unwrap();
                    }
                    if let Some(tx_fee_value) = sg_root
                        .lookup_node("/window/content/wallet/send_step4_layer/send_fee_value")
                    {
                        let prop = tx_fee_value.get_property("text_color").unwrap();
                        prop.set_f32(atom, Role::App, 3, 1.).unwrap();
                    }
                } else {
                    // Hide transaction fee
                    if let Some(tx_fee_label) = sg_root
                        .lookup_node("/window/content/wallet/send_step4_layer/send_fee_label")
                    {
                        let prop = tx_fee_label.get_property("text_color").unwrap();
                        prop.set_f32(atom, Role::App, 3, 0.).unwrap();
                    }
                    if let Some(tx_fee_value) = sg_root
                        .lookup_node("/window/content/wallet/send_step4_layer/send_fee_value")
                    {
                        let prop = tx_fee_value.get_property("text_color").unwrap();
                        prop.set_f32(atom, Role::App, 3, 0.).unwrap();
                    }
                }
            } else {
                // Reset the send button
                let atom = &mut redraw_clone.make_guard(gfxtag!("reset step4 send button"));
                if let Some(send_layer_node) =
                    sg_root.lookup_node("/window/content/wallet/send_step4_layer/send_btn_layer")
                {
                    send_layer_node
                        .set_property_bool(atom, Role::App, "is_visible", false)
                        .unwrap();
                }
                if let Some(send_layer_inactive_node) = sg_root
                    .lookup_node("/window/content/wallet/send_step4_layer/send_btn_layer_inactive")
                {
                    send_layer_inactive_node
                        .set_property_bool(atom, Role::App, "is_visible", true)
                        .unwrap();
                }
            }
        }
    });
    app.tasks.lock().push(listen_step4_visible);

    send_step4_layer
}
