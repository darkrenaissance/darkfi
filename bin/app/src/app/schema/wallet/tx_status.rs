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

use darkfi::tx::Transaction;
use darkfi_serial::Decodable;

use crate::{
    app::{
        node::{create_layer, create_text, create_vector_art},
        App,
    },
    expr,
    gfx::gfxtag,
    mesh::{COLOR_GREEN, COLOR_RED},
    prop::{
        Property, PropertyAtomicGuard, PropertyBool, PropertyColor, PropertyFloat32,
        PropertyPermission, PropertySubType, PropertyType, Role,
    },
    scene::{SceneNodePtr, Slot},
    theme::wire_color,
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
    cc.add_const_f32("HINT_H", HINT_H);
    cc.add_const_f32("PADDING_X", PADDING_X);
    cc.add_const_f32("PADDING_Y", PADDING_Y);
    cc.add_const_f32("RECIPIENT_INPUT_MARGIN", RECIPIENT_INPUT_MARGIN);
    cc.add_const_f32("RECIPIENT_INPUT_PADDING_X", RECIPIENT_INPUT_PADDING_X);

    let main_layer = wallet_layer.lookup_node("/main_layer").unwrap();

    // ============================================
    // Transaction status layer
    // ============================================
    let mut tx_status_layer = create_layer("tx_status_layer");

    // Add methods for plugin calls
    tx_status_layer
        .add_method(
            "set_tx_status",
            vec![
                ("tx_id", "Transaction ID", crate::scene::CallArgType::Str),
                ("status", "Status text", crate::scene::CallArgType::Str),
                ("amount", "Amount", crate::scene::CallArgType::Str),
                ("token_symbol", "Token symbol", crate::scene::CallArgType::Str),
                ("recipient", "Recipient address", crate::scene::CallArgType::Str),
            ],
            None,
        )
        .unwrap();

    tx_status_layer
        .add_method(
            "set_built_tx",
            vec![("tx", "Transaction", crate::scene::CallArgType::Hash)],
            None,
        )
        .unwrap();

    // Add tx_id property to store the transaction ID for status polling
    let mut prop = Property::new(
        "tx_id",
        PropertyType::Str,
        PropertySubType::Null,
        PropertyPermission::default(),
    );
    prop.set_defaults_str(vec!["".to_string()]).unwrap();
    tx_status_layer.add_property(prop).unwrap();

    // Add tx_id property to store the transaction ID for status polling
    let mut prop = Property::new(
        "tx_status",
        PropertyType::Enum,
        PropertySubType::Null,
        PropertyPermission::default(),
    );
    prop.set_enum_items(vec!["confirming", "confirmed", "error"]).unwrap();
    prop.set_default_enum(0, "confirming").unwrap();
    tx_status_layer.add_property(prop).unwrap();

    let mut prop = Property::new(
        "glow_confirmed_color",
        PropertyType::Float32,
        PropertySubType::Color,
        PropertyPermission { read: Role::ALL, write: Role::Theme },
    );
    prop.set_array_len(4);
    prop.set_defaults_f32(vec![0., 0., 0., 0.]).unwrap();
    tx_status_layer.add_property(prop).unwrap();

    let mut prop = Property::new(
        "glow_error_color",
        PropertyType::Float32,
        PropertySubType::Color,
        PropertyPermission { read: Role::ALL, write: Role::Theme },
    );
    prop.set_array_len(4);
    prop.set_defaults_f32(vec![0., 0., 0., 0.]).unwrap();
    tx_status_layer.add_property(prop).unwrap();

    // Height of the hint zone
    const HINT_H: f32 = PADDING_X + PADDING_Y + HINT_FONTSIZE * 2.;
    let mut prop = Property::new(
        "hint_h",
        PropertyType::Float32,
        PropertySubType::Pixel,
        PropertyPermission::default(),
    );
    prop.set_defaults_f32(vec![HINT_H]).unwrap();
    tx_status_layer.add_property(prop).unwrap();
    let hint_h_prop = tx_status_layer.get_property("hint_h").unwrap();

    let prop = tx_status_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    tx_status_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    tx_status_layer.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let tx_status_layer = tx_status_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(tx_status_layer.clone());
    create_back_shortcut(app, atom, &tx_status_layer).await;
    let tx_status_is_visible =
        PropertyBool::wrap(&tx_status_layer, Role::App, "is_visible", 0).unwrap();

    // Status headline
    let node = create_text("status");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, HEADER_HEIGHT + PADDING_Y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-tx-in-process").unwrap();
    // Class wiring: the status headline follows the shared wallet text token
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
    tx_status_layer.link(node);

    // Transaction info: "Sending" / "{amount} {token_symbol}" / "to" / "{recipient}"
    // stacked below each other, centered horizontally, inside a layer that is
    // vertically centered in the free space below the header.
    let info_h = PADDING_Y * 5. + BASE_FONTSIZE * 4. + 1.;
    cc.add_const_f32("TX_TOP", HEADER_HEIGHT);
    let tx_info_layer = create_layer("tx_info");
    tx_info_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let prop = tx_info_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc
        .compile(
            "
        info_h = PADDING_Y * 5 + BASE_FONTSIZE * 4 + 1;
        free_h = h - PADDING_X * 2 - BUTTON_HEIGHT - hint_h - TX_TOP;
        if free_h < info_h {
            TX_TOP
        } else {
            TX_TOP + (free_h - info_h) / 2
        }
        ",
        )
        .unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, info_h).unwrap();
    prop.add_depend(Role::App, &hint_h_prop, 0, "hint_h");
    tx_info_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let tx_info_layer = tx_info_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    tx_status_layer.link(tx_info_layer.clone());

    // "Sending" or "Sent"
    let node = create_text("action");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, PADDING_Y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-tx-sending").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    // Class wiring: the action text follows the shared wallet text token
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
    tx_info_layer.link(node);

    // Amount + token symbol
    let node = create_text("amount");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile("PADDING_Y * 2 + BASE_FONTSIZE").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    // Class wiring: the amount follows the wallet tx status value token
    wire_color(&node, "text_color", &theme, "wallet.tx_status_value_color").unwrap();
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
    tx_info_layer.link(node);

    // "to"
    let node = create_text("to");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile("PADDING_Y * 3 + BASE_FONTSIZE * 2").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-tx-to").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    // Class wiring: the "to" label follows the shared wallet text token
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
    tx_info_layer.link(node);

    // Recipient address
    let node = create_text("recipient");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile("PADDING_Y * 4 + BASE_FONTSIZE * 3").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    node.set_property_enum(atom, Role::App, "overflow_wrap", "anywhere").unwrap();
    // Class wiring: the recipient address follows the wallet tx status
    // recipient token (distinct from the send-flow recipient color)
    wire_color(&node, "text_color", &theme, "wallet.tx_status_recipient_color").unwrap();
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
    tx_info_layer.link(node);

    // Hint text. Only shown while the tx is confirming (see the
    // "tx_status" property subscription below). Wrapped in its own layer
    // since Text has no is_visible property.
    let hint_layer = create_layer("hint_layer");
    hint_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let prop = hint_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    hint_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let hint_layer = hint_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    tx_status_layer.link(hint_layer.clone());

    let hint_node = create_text("hint");
    let prop = hint_node.get_property("rect").unwrap();
    let code = cc.compile("w / 2 - (HINT_FONTSIZE * 0.7 * 31) / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile("h - PADDING_X - HINT_H + PADDING_Y").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("HINT_FONTSIZE * 0.7 * 31").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, HINT_FONTSIZE / 2.).unwrap();
    hint_node.get_property("font_size").unwrap().set_default_f32(0, HINT_FONTSIZE).unwrap();
    hint_node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    hint_node
        .set_property_str(
            atom,
            Role::App,
            "text",
            "You can close this screen while the transaction is confirming.",
        )
        .unwrap();
    // Class wiring: the hint follows the shared wallet muted token
    wire_color(&hint_node, "text_color", &theme, "wallet.muted_color").unwrap();
    hint_node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let hint_node = hint_node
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
    hint_layer.link(hint_node);

    // Separator line
    create_separator_expr(
        app,
        atom,
        &tx_status_layer,
        "hint_separator",
        &mut cc,
        "h - PADDING_X * 2 - BUTTON_HEIGHT - hint_h",
        false,
    )
    .await
    .get_property("rect")
    .unwrap()
    .add_depend(Role::App, &hint_h_prop, 0, "hint_h");

    // Close button
    let node = create_bottom_button(
        app,
        atom,
        &tx_status_layer,
        "close_btn",
        &mut cc,
        Some("wallet-close"),
        &window_scale,
        i18n_fish,
    )
    .await;

    // Move the button group above the hint zone
    let btn_layer = tx_status_layer.lookup_node("/close_btn_layer").unwrap();
    let prop = btn_layer.get_property("rect").unwrap();
    let code = cc.compile("h - PADDING_X - BUTTON_HEIGHT - hint_h").unwrap();
    prop.set_expr(atom, Role::App, 1, code).unwrap();
    prop.add_depend(Role::App, &hint_h_prop, 0, "hint_h");

    let main_is_visible = PropertyBool::wrap(&main_layer, Role::App, "is_visible", 0).unwrap();
    let redraw = app.redraw_trigger.clone();
    let tx_status_is_visible1 = tx_status_is_visible.clone();
    let send_tx_data2 = send_tx_data.clone();
    let (slot, recvr) = Slot::new("tx_status_close_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("tx status close button"));
            tx_status_is_visible1.set(atom, false);
            main_is_visible.set(atom, true);

            // Reset send_tx_data
            *send_tx_data2.lock().unwrap() = SendTxData::new();

            // TODO: reset all send inputs
        }
    });
    app.tasks.lock().push(listen_click);

    // Subscribe to method for receiving tx status updates from drk plugin
    let set_tx_status_sub = tx_status_layer.subscribe_method_call("set_tx_status").unwrap();
    let tx_status_layer_clone = tx_status_layer.clone();
    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    app.tasks.lock().push(app.ex.spawn(async move {
        while let Ok(mcall) = set_tx_status_sub.receive().await {
            let atom = &mut redraw.make_guard(gfxtag!("set_tx_status"));

            let mut cur = std::io::Cursor::new(mcall.data);
            let tx_id = Option::<String>::decode(&mut cur).unwrap();
            let confirmed = Option::<bool>::decode(&mut cur).unwrap();
            let amount = Option::<String>::decode(&mut cur).unwrap();
            let token_symbol = Option::<String>::decode(&mut cur).unwrap();
            let recipient_str = Option::<String>::decode(&mut cur).unwrap();

            // Store the tx_id
            if let Some(id) = tx_id.as_ref() {
                tx_status_layer_clone.set_property_str(atom, Role::App, "tx_id", id).unwrap();
            }

            // Store the tx_status
            if let Some(confirmed) = confirmed {
                let status = match confirmed {
                    false => "confirming",
                    true => "confirmed",
                };
                tx_status_layer_clone
                    .set_property_enum(atom, Role::App, "tx_status", status)
                    .unwrap();
            }

            // Update transaction info display
            if let (Some(amount), Some(token_symbol), Some(recipient_str)) =
                (amount, token_symbol, recipient_str)
            {
                if let Some(tx_info_amount) =
                    sg_root.lookup_node("/window/content/wallet/tx_status_layer/tx_info/amount")
                {
                    let amount_text = format!("{} {}", amount, token_symbol);
                    tx_info_amount.set_property_str(atom, Role::App, "text", amount_text).unwrap();
                }

                if let Some(tx_info_recipient) =
                    sg_root.lookup_node("/window/content/wallet/tx_status_layer/tx_info/recipient")
                {
                    tx_info_recipient
                        .set_property_str(atom, Role::App, "text", format_address(&recipient_str))
                        .unwrap();
                }
            }
        }
    }));

    // Subscribe to method for receiving built transaction
    let set_built_tx_sub = tx_status_layer.subscribe_method_call("set_built_tx").unwrap();
    let send_tx_data2 = send_tx_data.clone();
    app.tasks.lock().push(app.ex.spawn(async move {
        while let Ok(mcall) = set_built_tx_sub.receive().await {
            let mut cur = std::io::Cursor::new(mcall.data);
            let tx = Transaction::decode(&mut cur).unwrap();

            send_tx_data2.lock().unwrap().tx = Some(tx);
            send_tx_data2.lock().unwrap().tx_built = true;
        }
    }));

    // Subscribe to the current tx status and update the screen accordingly
    let status_prop = tx_status_layer.get_property("tx_status").unwrap();
    let text_sub = status_prop.subscribe_modify();
    let redraw = app.redraw_trigger.clone();
    let action_node = tx_status_layer.lookup_node("/tx_info/action").unwrap();
    let status_node = tx_status_layer.lookup_node("/status").unwrap();
    let hint_layer = tx_status_layer.lookup_node("/hint_layer").unwrap();
    let hint_layer_is_visible =
        PropertyBool::wrap(&hint_layer, Role::App, "is_visible", 0).unwrap();

    let listen_status_text = {
        let redraw = redraw.clone();
        app.ex.spawn(async move {
            while let Ok(_) = text_sub.receive().await {
                let atom = &mut redraw.make_guard(gfxtag!("tx status updated"));

                let status = status_prop.get_enum(0).unwrap();

                // Toggle hint
                let confirming = status == "confirming";
                hint_layer_is_visible.set(atom, confirming);
                hint_h_prop
                    .set_f32(atom, Role::App, 0, if confirming { HINT_H } else { 0. })
                    .unwrap();

                // Update headline text + color
                let (headline, headline_color) = match status.as_str() {
                    "confirmed" => ("wallet-tx-confirmed", COLOR_GREEN),
                    "error" => ("wallet-tx-failed", COLOR_RED),
                    _ => ("wallet-tx-in-process", [0.5725, 1., 0.898, 1.]),
                };
                status_node.set_property_str(atom, Role::App, "text", headline).unwrap();
                let prop = status_node.get_property("text_color").unwrap();
                for i in 0..4 {
                    prop.set_f32(atom, Role::App, i, headline_color[i]).unwrap();
                }

                // Update action text
                let text = match status.as_str() {
                    "confirmed" => "wallet-tx-sent",
                    "error" => "wallet-tx-failed-to-send",
                    _ => "wallet-tx-sending",
                };
                action_node.set_property_str(atom, Role::App, "text", text).unwrap();
            }
        })
    };
    app.tasks.lock().push(listen_status_text);

    tx_status_layer
}
