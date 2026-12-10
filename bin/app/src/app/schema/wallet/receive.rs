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

use crate::{
    app::{
        node::{create_button, create_layer, create_text, create_vector_art},
        App,
    },
    expr,
    mesh::COLOR_CYAN,
    prop::{PropertyAtomicGuard, PropertyFloat32, PropertyStr, Role},
    scene::{SceneNodePtr, Slot},
    shape,
    theme::{wire_color, wire_shape},
    ui::{Button, Layer, Text, VectorArt, VectorShape},
    util::{clipboard, i18n::I18nBabelFish},
};

use super::{data::*, util::*};

pub async fn make(
    app: &App,
    wallet_layer: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    window_scale: PropertyFloat32,
) -> SceneNodePtr {
    let atom = &mut PropertyAtomicGuard::none();

    let mut cc = expr::Compiler::new();
    cc.add_const_f32("PADDING_Y", PADDING_Y);
    cc.add_const_f32("COPY_WIDTH", COPY_WIDTH);

    // Receive layer
    let receive_layer = create_layer("receive_layer");
    let prop = receive_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    receive_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    receive_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let receive_layer = receive_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(receive_layer.clone());

    create_back_shortcut(app, atom, &receive_layer).await;

    let mut y = 0.;

    y += HEADER_HEIGHT;

    create_title(
        app,
        atom,
        &receive_layer,
        &window_scale,
        i18n_fish,
        "receive",
        "wallet-receive-title",
        &mut y,
    )
    .await;

    create_subtitle(
        app,
        atom,
        &receive_layer,
        &window_scale,
        i18n_fish,
        "address",
        "wallet-primary-address",
        &mut y,
    )
    .await;

    create_separator(app, atom, &receive_layer, "address_separator", &mut y, true).await;

    // Address display
    let node = create_text("receive_address");
    let addr_h_prop = node.get_property("content_size").unwrap();
    let receive_address_text = PropertyStr::wrap(&node, Role::App, "text", 0).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_Y).unwrap();
    let code = cc.compile("w - COPY_WIDTH").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BASE_FONTSIZE * 2.).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BUTTON_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "").unwrap();
    node.set_property_enum(atom, Role::App, "overflow_wrap", "anywhere").unwrap();
    // Class wiring: the address value follows the shared wallet value token
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.value_color").unwrap();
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
    receive_layer.link(node);

    // Address background
    let addr_bg_node = create_vector_art("receive_address_bg");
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
    receive_layer.link(addr_bg_node);

    // Copy button
    let node = create_vector_art("receive_copy_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - COPY_WIDTH / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile(format!("{y} + (PADDING_Y * 2. + addr_height) / 2")).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, 500.).unwrap();
    prop.set_default_f32(3, 500.).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let shape = shape::create_copy(COLOR_CYAN).scaled(COPY_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    receive_layer.link(node);

    let node = create_button("receive_copy_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, y).unwrap();
    let code = cc.compile("w").unwrap();
    prop.set_default_expr(2, code).unwrap();
    let code = cc.compile("PADDING_Y * 2 + addr_height").unwrap();
    prop.set_default_expr(3, code).unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();

    let (slot, recvr) = Slot::new("receive_copy_clicked");
    node.register("click", slot).unwrap();
    let sg_root = app.sg_root.clone();
    let receive_address_text2 = receive_address_text.clone();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let addr = receive_address_text2.get();
            info!(target: "app", "Copy receive address: {addr}");
            clipboard::set(&addr);

            // Show tooltip
            if let Some(tooltip) =
                sg_root.lookup_node("/window/content/wallet/receive_layer/receive_copy_tooltip")
            {
                let _ = tooltip.call_method("show", vec![]).await;
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    receive_layer.link(node);

    // Create tooltip
    let (tooltip, tooltip_width) = create_tooltip(
        "receive_copy_tooltip",
        app,
        &receive_layer,
        "copied",
        atom,
        window_scale.clone(),
        i18n_fish,
    )
    .await;

    // Position tooltip
    let tooltip_y_expr = cc.compile(format!("{y} + PADDING_Y * 3 + addr_height + 1")).unwrap();
    let tooltip_x_expr = cc.compile(format!("(w - {tooltip_width}) / 2")).unwrap();
    let tooltip_rect = tooltip.get_property("rect").unwrap();
    tooltip_rect.set_expr(atom, Role::App, 0, tooltip_x_expr).unwrap();
    tooltip_rect.set_expr(atom, Role::App, 1, tooltip_y_expr).unwrap();
    tooltip_rect.add_depend(Role::App, &addr_h_prop, 1, "addr_height");

    let sep = create_separator_expr(
        app,
        atom,
        &receive_layer,
        "receive_address_separator",
        &mut cc,
        &format!("{y} + PADDING_Y * 2 + addr_height + 1"),
        true,
    )
    .await;
    let prop = sep.get_property("rect").unwrap();
    prop.add_depend(Role::App, &addr_h_prop, 1, "addr_height");

    receive_layer
}
