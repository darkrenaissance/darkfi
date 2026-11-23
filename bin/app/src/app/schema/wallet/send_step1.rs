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

use darkfi_serial::Decodable;

use crate::{
    app::{
        node::{create_layer, create_tokentable},
        App,
    },
    expr,
    gfx::gfxtag,
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, Role},
    scene::{SceneNodePtr, Slot},
    theme::{wire_color, wire_shape},
    ui::{Layer, TokenRow, TokenTable},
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
    // Step 1: Pick token layer
    // ============================================
    let send_step1_layer = create_layer("send_step1_layer");
    let prop = send_step1_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    send_step1_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    send_step1_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let send_step1_layer = send_step1_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(send_step1_layer.clone());
    create_back_shortcut(app, atom, &send_step1_layer).await;
    let step1_is_visible =
        PropertyBool::wrap(&send_step1_layer, Role::App, "is_visible", 0).unwrap();

    let mut y = 0.;

    y += HEADER_HEIGHT;

    create_title(
        app,
        atom,
        &send_step1_layer,
        &window_scale,
        i18n_fish,
        "send",
        "wallet-send-title",
        &mut y,
    )
    .await;

    create_subtitle(
        app,
        atom,
        &send_step1_layer,
        &window_scale,
        i18n_fish,
        "pick_label",
        "wallet-pick-token",
        &mut y,
    )
    .await;

    create_separator(app, atom, &send_step1_layer, "pick_label_separator", &mut y, false).await;

    let send_tokens_table = create_tokentable("tokens_table");
    let prop = send_tokens_table.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, y).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    send_tokens_table.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    send_tokens_table.get_property("padding_x").unwrap().set_default_f32(0, PADDING_X).unwrap();
    send_tokens_table.get_property("padding_y").unwrap().set_default_f32(0, PADDING_Y).unwrap();
    send_tokens_table.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    send_tokens_table.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    // Class wiring: the token table follows the shared wallet text token,
    // and its row separators the shared separator shape token.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&send_tokens_table, "text_color", &theme, "wallet.text_color").unwrap();
    wire_shape(&send_tokens_table, "separator_shape", &theme, "separator_shape").unwrap();

    let send_tokens_table = send_tokens_table
        .setup(|me| TokenTable::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    send_step1_layer.link(send_tokens_table.clone());

    let (slot, recvr) = Slot::new("token_row_clicked");
    send_tokens_table.register("row_click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let send_tx_data2 = send_tx_data.clone();
    let step1_is_visible3 = step1_is_visible.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(data) = recvr.recv().await {
            let mut cur = std::io::Cursor::new(data);
            if let Ok(row) = TokenRow::decode(&mut cur) {
                let mut data = send_tx_data2.lock().unwrap();
                data.token_symbol = Some(row.symbol.clone());
                data.token_id = Some(row.id);
                drop(data);

                let atom = &mut redraw.make_guard(gfxtag!("token selection"));
                if let Some(selected_token_symbol) = sg_root.lookup_node(
                    "/window/content/wallet/send_step2_layer/send_selected_token_symbol",
                ) {
                    selected_token_symbol
                        .set_property_str(atom, Role::App, "text", &row.symbol)
                        .unwrap();
                }

                step1_is_visible3.set(atom, false);
                if let Some(step2) = sg_root.lookup_node("/window/content/wallet/send_step2_layer")
                {
                    step2.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
                }
            }
        }
    });
    app.tasks.lock().push(listen_click);

    send_step1_layer
}
