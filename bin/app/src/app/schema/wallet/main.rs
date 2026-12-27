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

use darkfi_serial::{Decodable, Encodable};

use crate::{
    app::{
        node::{
            create_button, create_chatview, create_layer, create_shortcut, create_text,
            create_tokentable, create_vector_art,
        },
        App,
    },
    expr,
    gfx::{gfxtag, Point},
    mesh::{rgba, COLOR_CYAN, COLOR_MINT},
    prop::{PropertyAtomicGuard, PropertyBool, PropertyFloat32, Role},
    scene::{Pimpl, SceneNodePtr, Slot},
    shape, text,
    theme::{wire_color, wire_shape},
    ui::{
        chatview::{MessageId, FEED_CHANNEL},
        Button, ChatView, Layer, Shortcut, Text, TokenTable, VectorArt, VectorShape,
    },
    util::i18n::I18nBabelFish,
};

use super::{data::*, util::*};

pub async fn make(
    app: &App,
    wallet_layer: SceneNodePtr,
    i18n_fish: &I18nBabelFish,
    window_scale: PropertyFloat32,
) -> SceneNodePtr {
    let atom = &mut PropertyAtomicGuard::none();
    let theme = app.sg_root.lookup_node("/theme").unwrap();

    let mut cc = expr::Compiler::new();
    cc.add_const_f32("HEADER_HEIGHT", HEADER_HEIGHT);
    cc.add_const_f32("TOKEN_ROW_HEIGHT", TOKEN_ROW_HEIGHT);
    cc.add_const_f32("PADDING_X", PADDING_X);
    cc.add_const_f32("PADDING_Y", PADDING_Y);
    cc.add_const_f32("TITLE_FONTSIZE", TITLE_FONTSIZE);
    cc.add_const_f32("BUTTON_HEIGHT", BUTTON_HEIGHT);
    cc.add_const_f32("BUTTON_FONTSIZE", BUTTON_FONTSIZE);
    cc.add_const_f32("ROW_HEIGHT", ROW_HEIGHT);

    // ============================================
    // Main Wallet Layer
    // ============================================
    let main_layer = create_layer("main_layer");
    let prop = main_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    main_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    main_layer.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let main_layer = main_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    wallet_layer.link(main_layer.clone());

    let main_is_visible = PropertyBool::wrap(&main_layer, Role::App, "is_visible", 0).unwrap();

    // ============================================
    // Feed Layer (bottom half of the screen)
    // ============================================
    cc.add_const_f32("FEED_LAYER_MARGIN", FEED_LAYER_MARGIN);
    cc.add_const_f32("FEED_LAYER_PADDING", FEED_LAYER_PADDING);
    cc.add_const_f32("FEED_HEADER_HEIGHT", FEED_HEADER_HEIGHT);
    cc.add_const_f32("FEED_HEADER_PAD", FEED_HEADER_PAD);
    cc.add_const_f32("FEED_ARROW_SCALE", FEED_ARROW_SCALE);

    // Renders above the chat-menu button bg and the logo (z 3/4) so
    // the feed always stays on top of them.
    const FEED_LAYER_Z: u32 = 2;

    let feed_layer = create_layer("feed_layer");
    let prop = feed_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, FEED_LAYER_MARGIN).unwrap();
    let code = cc.compile("h / 2 + FEED_LAYER_MARGIN").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - 2 * FEED_LAYER_MARGIN").unwrap();
    prop.set_default_expr(2, code).unwrap();
    let code = cc.compile("h / 2 - 2 * FEED_LAYER_MARGIN").unwrap();
    prop.set_default_expr(3, code).unwrap();
    feed_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    feed_layer.set_property_u32(atom, Role::App, "z_index", FEED_LAYER_Z).unwrap();
    let feed_layer = feed_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    // Child of the main wallet layer: shows with the main screen and
    // hides with it when navigating to send/receive screens.
    main_layer.link(feed_layer.clone());
    let feed_layer_is_visible =
        PropertyBool::wrap(&feed_layer, Role::App, "is_visible", 0).unwrap();

    // Feed layer background
    let node = create_vector_art("bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    wire_shape(&node, "shape", &theme, "wallet.feed_bg_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    feed_layer.link(node);

    // Feed border
    let node = create_vector_art("border");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    wire_shape(&node, "shape", &theme, "wallet.feed_border_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    feed_layer.link(node);

    // The global feed chatview, bound to the reserved `*` pseudo-channel.
    // Starts below the feed header band; inset from the layer's sides
    // and bottom by FEED_LAYER_PADDING (the top is flush under the
    // header). Channel labels are forced on (the feed is unread
    // without them).
    let node = create_chatview("feed_chatty");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, FEED_LAYER_PADDING).unwrap();
    prop.set_default_f32(1, FEED_HEADER_HEIGHT).unwrap();
    let code = cc.compile("w - 2 * FEED_LAYER_PADDING").unwrap();
    prop.set_default_expr(2, code).unwrap();
    let code = cc.compile("h - FEED_HEADER_HEIGHT - FEED_LAYER_PADDING").unwrap();
    prop.set_default_expr(3, code).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, FEED_FONTSIZE).unwrap();
    node.get_property("timestamp_font_size")
        .unwrap()
        .set_default_f32(0, FEED_TIMESTAMP_FONTSIZE)
        .unwrap();
    node.get_property("timestamp_width").unwrap().set_default_f32(0, FEED_TIMESTAMP_WIDTH).unwrap();
    node.get_property("line_height").unwrap().set_default_f32(0, FEED_LINE_HEIGHT).unwrap();
    node.get_property("message_spacing").unwrap().set_default_f32(0, FEED_MESSAGE_SPACING).unwrap();
    node.get_property("baseline").unwrap().set_default_f32(0, FEED_BASELINE).unwrap();
    node.set_property_f32(atom, Role::App, "wheel_page_frac", 0.2).unwrap();
    node.set_property_bool(atom, Role::App, "show_channel", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();

    // Class wiring onto the shared /theme tokens.
    wire_color(&node, "timestamp_color", &theme, "chatview.timestamp_color").unwrap();
    wire_color(&node, "text_color", &theme, "chatview.text_color").unwrap();
    wire_color(&node, "hi_bg_color", &theme, "chatview.hi_bg_color").unwrap();

    let kv_db = app.kv_db.get().expect("app kvdb set in setup()").clone();
    let feed_chatty = node
        .setup(|me| {
            ChatView::new(
                me,
                kv_db,
                window_scale.clone(),
                i18n_fish.clone(),
                app.renderer.clone(),
                app.redraw_trigger.clone(),
                app.ex.clone(),
            )
        })
        .await;
    feed_layer.link(feed_chatty.clone());

    // Type-node styling: privmsg + date separator.
    let privmsg_node = feed_chatty.lookup_node("/privmsg").expect("privmsg type node");
    privmsg_node.set_property_f32(atom, Role::App, "cap_max_height", 1000.).unwrap();
    wire_color(&privmsg_node, "action_text_color", &theme, "chatview.action_text_color").unwrap();
    wire_color(&privmsg_node, "url_text_color", &theme, "chatview.url_text_color").unwrap();
    wire_color(&privmsg_node, "highlight_text_color", &theme, "chatview.highlight_text_color")
        .unwrap();
    wire_color(&privmsg_node, "mention_text_color", &theme, "chatview.mention_text_color").unwrap();
    wire_color(&privmsg_node, "channel_color", &theme, "chatview.channel_color").unwrap();
    let prop = privmsg_node.get_property("url_bg_color").unwrap();
    prop.set_default_f32_multi(&[0., 0.13, 0.08, 1.]).unwrap();
    privmsg_node.get_property("url_bg_border_size").unwrap().set_default_f32(0, 1.).unwrap();
    let prop = privmsg_node.get_property("url_bg_border_color").unwrap();
    prop.set_default_f32_multi(&[0.11, 0.6, 0.63, 1.]).unwrap();
    let prop = privmsg_node.get_property("highlight_bg_color").unwrap();
    prop.set_default_f32_multi(&[0.15, 0.13, 0.12, 1.]).unwrap();
    let prop = privmsg_node.get_property("mention_bg_color").unwrap();
    prop.set_default_f32_multi(&[0.15, 0.11, 0.20, 1.]).unwrap();
    // Channel label chip: same values as the chat screen.
    let prop = privmsg_node.get_property("channel_bg_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x263B3Cff)).unwrap();
    let prop = privmsg_node.get_property("channel_border_color").unwrap();
    prop.set_default_f32_multi(&rgba!(0x689AA5ff)).unwrap();
    privmsg_node.get_property("channel_border_size").unwrap().set_default_f32(0, 1.).unwrap();
    privmsg_node
        .get_property("channel_font_size")
        .unwrap()
        .set_default_f32(0, FEED_TIMESTAMP_FONTSIZE)
        .unwrap();
    privmsg_node
        .get_property("channel_spacing")
        .unwrap()
        .set_default_f32(0, FEED_CHANNEL_SPACING)
        .unwrap();

    // "Copied link" overlay styling
    let prop = privmsg_node.get_property("url_copy_fg_color").unwrap();
    prop.set_default_f32_multi(&[0., 0.94, 1., 1.]).unwrap();
    let prop = privmsg_node.get_property("url_copy_bg_color").unwrap();
    prop.set_default_f32_multi(&[0.1, 0.1, 0.1, 0.9]).unwrap();
    privmsg_node
        .get_property("url_copy_font_size")
        .unwrap()
        .set_default_f32(0, FEED_FONTSIZE)
        .unwrap();
    privmsg_node
        .get_property("url_copy_padding")
        .unwrap()
        .set_default_f32(0, FEED_ACTION_PADDING)
        .unwrap();
    privmsg_node.set_property_f32(atom, Role::App, "url_copy_offset", FEED_ACTION_PADDING).unwrap();

    let prop = privmsg_node.get_property("nick_colors").unwrap();
    #[rustfmt::skip]
    let nick_colors = [
        0.00, 0.94, 1.00, 1.,
        0.36, 1.00, 0.69, 1.,
        0.29, 1.00, 0.45, 1.,
        0.00, 0.73, 0.38, 1.,
        0.21, 0.67, 0.67, 1.,
        0.56, 0.61, 1.00, 1.,
        0.84, 0.48, 1.00, 1.,
        1.00, 0.61, 0.94, 1.,
        1.00, 0.36, 0.48, 1.,
        1.00, 0.30, 0.00, 1.,
    ];
    prop.set_default_f32_multi(&nick_colors).unwrap();

    let datemsg_node = feed_chatty.lookup_node("/datemsg").expect("datemsg type node");
    datemsg_node.get_property("font_size").unwrap().set_default_f32(0, FEED_DATE_FONTSIZE).unwrap();
    let prop = datemsg_node.get_property("color").unwrap();
    prop.set_default_f32_multi(&[0.5, 0.5, 0.5, 1.]).unwrap();

    // Clicking a channel label navigates to the chat screen and opens
    // that channel (mirrors the channels-menu click path).
    {
        let (slot, recvr) = Slot::new("feed_channel_nav");
        privmsg_node.register("channel_clicked", slot).unwrap();
        let sg_root = app.sg_root.clone();
        let redraw = app.redraw_trigger.clone();
        let listen_channel = app.ex.spawn(async move {
            while let Ok(data) = recvr.recv().await {
                let mut cur = std::io::Cursor::new(&data);
                let Ok(_id) = MessageId::decode(&mut cur) else { continue };
                let Ok(channel) = String::decode(&mut cur) else { continue };
                if channel == FEED_CHANNEL {
                    continue
                }
                let atom = &mut redraw.make_guard(gfxtag!("feed channel nav"));
                let Some(chat_screen) = sg_root.lookup_node("/window/content/chat") else {
                    continue
                };
                chat_screen.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
                let wallet_screen = sg_root.lookup_node("/window/content/wallet").unwrap();
                wallet_screen.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
                let Some(node) = sg_root.lookup_node("/window/content/chat/main_chat_layer") else {
                    continue
                };
                node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
                let menu_node = sg_root.lookup_node("/window/content/chat/menu_layer").unwrap();
                menu_node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
                let chatty = node.lookup_node("/content/chatty").unwrap();
                let mut chan_data = vec![];
                channel.encode(&mut chan_data).unwrap();
                let _ = chatty.call_method("set_channel", chan_data).await;
            }
        });
        app.tasks.lock().push(listen_channel);
    }

    // Bind to the feed. Direct pimpl call (not the method bus): the
    // bus has no buffering, so a call before the node's start()
    // subscribes would be silently dropped. The loader's wake flag
    // persists, so binding before start() spawns the pump is safe.
    let Pimpl::ChatView(feed_view) = feed_chatty.pimpl() else { unreachable!() };
    feed_view.handle_set_channel(FEED_CHANNEL.to_string()).await;

    // The feed header: bg band, "CHAT" label on the left, a down
    // arrow on the right, and a full-header toggle button. Built into
    // both the expanded feed layer and the rolled-up strip below.
    let hide_feed_btn =
        make_feed_header(app, &feed_layer, &cc, &theme, &window_scale, i18n_fish, false)
            .await
            .expect("feed header");

    // ============================================
    // Feed Rolled Layer (header-only strip)
    // ============================================
    // Sits at the bottom edge of where the feed layer ends: the layer
    // bottom minus the header height, exactly one header tall.
    let feed_rolled_layer = create_layer("feed_rolled_layer");
    let prop = feed_rolled_layer.get_property("rect").unwrap();
    prop.set_default_f32(0, FEED_LAYER_MARGIN).unwrap();
    let code = cc.compile("h - FEED_LAYER_MARGIN - FEED_HEADER_HEIGHT").unwrap();
    prop.set_default_expr(1, code).unwrap();
    let code = cc.compile("w - 2 * FEED_LAYER_MARGIN").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, FEED_HEADER_HEIGHT).unwrap();
    feed_rolled_layer.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    feed_rolled_layer.set_property_u32(atom, Role::App, "z_index", FEED_LAYER_Z).unwrap();
    let feed_rolled_layer = feed_rolled_layer
        .setup(|me| Layer::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    main_layer.link(feed_rolled_layer.clone());
    let feed_rolled_layer_is_visible =
        PropertyBool::wrap(&feed_rolled_layer, Role::App, "is_visible", 0).unwrap();

    // Rolled strip background
    let node = create_vector_art("bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 0).unwrap();
    wire_shape(&node, "shape", &theme, "wallet.feed_bg_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    feed_rolled_layer.link(node);

    // Rolled strip border
    let node = create_vector_art("border");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    wire_shape(&node, "shape", &theme, "wallet.feed_border_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    feed_rolled_layer.link(node);

    // Same header construction as the expanded layer.
    let show_feed_btn =
        make_feed_header(app, &feed_rolled_layer, &cc, &theme, &window_scale, i18n_fish, true)
            .await
            .expect("feed header");

    // Clicking the expanded header rolls the feed up (full layer
    // hides, header-only strip shows); clicking the rolled header
    // expands it again.
    {
        let (slot, recvr) = Slot::new("hide_feed");
        hide_feed_btn.register("click", slot).unwrap();
        let feed_vis = feed_layer_is_visible.clone();
        let rolled_vis = feed_rolled_layer_is_visible.clone();
        let redraw = app.redraw_trigger.clone();
        let listen = app.ex.spawn(async move {
            while let Ok(_) = recvr.recv().await {
                let atom = &mut redraw.make_guard(gfxtag!("hide_feed"));
                feed_vis.set(atom, false);
                rolled_vis.set(atom, true);
            }
        });
        app.tasks.lock().push(listen);
    }

    {
        let (slot, recvr) = Slot::new("show_feed");
        show_feed_btn.register("click", slot).unwrap();
        let feed_vis = feed_layer_is_visible.clone();
        let rolled_vis = feed_rolled_layer_is_visible.clone();
        let redraw = app.redraw_trigger.clone();
        let listen = app.ex.spawn(async move {
            while let Ok(_) = recvr.recv().await {
                let atom = &mut redraw.make_guard(gfxtag!("show_feed"));
                feed_vis.set(atom, true);
                rolled_vis.set(atom, false);
            }
        });
        app.tasks.lock().push(listen);
    }

    // Back shortcut: collapse the expanded global feed.
    // Reuse the existing hide-feed button handler.
    let node = create_shortcut("feed_back_shortcut");

    #[cfg(target_os = "android")]
    node.set_property_str(atom, Role::App, "key", "back").unwrap();
    #[cfg(target_os = "macos")]
    node.set_property_str(atom, Role::App, "key", "logo+left").unwrap();
    #[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
    node.set_property_str(atom, Role::App, "key", "alt+left").unwrap();

    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();

    let (slot, recvr) = Slot::new("feed_back_pressed");
    node.register("shortcut", slot).unwrap();

    let hide_feed_btn_back = hide_feed_btn.clone();
    let listen_back = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            hide_feed_btn_back.trigger("click", vec![]).await.unwrap();
        }
    });
    feed_layer.push_task(listen_back);
    let node = node.setup(|me| Shortcut::new(me)).await;
    feed_layer.link(node);

    // Back arrow
    let node = create_vector_art("wallet_back_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, BACKARROW_X).unwrap();
    prop.set_default_f32(1, BACKARROW_Y).unwrap();
    prop.set_default_f32(2, BACKARROW_SCALE).unwrap();
    prop.set_default_f32(3, BACKARROW_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", false).unwrap();
    let shape = shape::create_back_arrow([0., 1., 1., 1.]).scaled(BACKARROW_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    wallet_layer.link(node.clone());
    let back_bg_is_visible = PropertyBool::wrap(&node, Role::App, "is_visible", 0).unwrap();

    // Back button
    let node = create_button("wallet_back_btn");
    node.set_property_bool(atom, Role::App, "is_active", false).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 10).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, HEADER_HEIGHT).unwrap();

    let redraw = app.redraw_trigger.clone();
    let sg_root = app.sg_root.clone();
    let main_is_visible1 = main_is_visible.clone();
    let (slot, recvr) = Slot::new("wallet_back_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            let atom = &mut redraw.make_guard(gfxtag!("wallet back button"));
            let tx_status_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/tx_status_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();
            let step4_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/send_step4_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();
            let step3_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/send_step3_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();
            let step2_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/send_step2_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();
            let step1_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/send_step1_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();
            let receive_is_visible = PropertyBool::wrap(
                &sg_root.lookup_node("/window/content/wallet/receive_layer").unwrap(),
                Role::App,
                "is_visible",
                0,
            )
            .unwrap();

            if tx_status_is_visible.get() {
                tx_status_is_visible.set(atom, false);
                main_is_visible1.set(atom, true);
                continue
            }

            if step4_is_visible.get() {
                step4_is_visible.set(atom, false);
                step3_is_visible.set(atom, true);
                continue
            }

            if step3_is_visible.get() {
                if let Some(error_node) =
                    sg_root.lookup_node("/window/content/wallet/send_step3_layer/error")
                {
                    error_node.set_property_str(atom, Role::App, "text", "").unwrap();
                }
                step3_is_visible.set(atom, false);
                step2_is_visible.set(atom, true);
                continue
            }

            if step2_is_visible.get() {
                step2_is_visible.set(atom, false);
                step1_is_visible.set(atom, true);
                continue
            }

            if step1_is_visible.get() {
                step1_is_visible.set(atom, false);
                main_is_visible1.set(atom, true);
                continue
            }

            if receive_is_visible.get() {
                receive_is_visible.set(atom, false);
                main_is_visible1.set(atom, true);
            }
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    wallet_layer.link(node.clone());
    let back_btn_is_active = PropertyBool::wrap(&node, Role::App, "is_active", 0).unwrap();

    // Main menu button bg (blue box placeholder). Same spot the back
    // button takes on the wallet subscreens.
    let node = create_vector_art("main_menu_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, BACKARROW_BG_W / 2.).unwrap();
    prop.set_default_f32(1, HEADER_HEIGHT / 2.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, HEADER_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 4).unwrap();
    node.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
    let shape = shape::create_darkfi_logo([1., 1., 1., 1.]).scaled(DARKFI_LOGO_SCALE);
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    wallet_layer.link(node.clone());
    let main_menu_bg_is_visible = PropertyBool::wrap(&node, Role::App, "is_visible", 0).unwrap();

    // Main menu button, only active on the main wallet screen
    let node = create_button("main_menu_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 10).unwrap();
    node.set_property_u32(atom, Role::App, "priority", 10).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_f32(2, BACKARROW_BG_W).unwrap();
    prop.set_default_f32(3, HEADER_HEIGHT).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let (slot, recvr) = Slot::new("main_menu_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            info!(target: "app::wallet", "clicked main menu");
            let main_menu_layer = sg_root.lookup_node("/window/content/main_menu_layer").unwrap();
            let main_menu_is_visible =
                PropertyBool::wrap(&main_menu_layer, Role::App, "is_visible", 0).unwrap();

            let dismiss_btn =
                sg_root.lookup_node("/window/content/wallet/main_menu_dismiss_btn").unwrap();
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
    wallet_layer.link(node.clone());
    let main_menu_btn_is_active = PropertyBool::wrap(&node, Role::App, "is_active", 0).unwrap();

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

    let (dismiss_slot, dismiss_recvr) = Slot::new("wallet_main_menu_dismiss");
    node.register("click", dismiss_slot).unwrap();

    let sg_root_dismiss = app.sg_root.clone();
    let redraw_dismiss = app.redraw_trigger.clone();

    let listen_dismiss = app.ex.spawn(async move {
        while dismiss_recvr.recv().await.is_ok() {
            let atom = &mut redraw_dismiss.make_guard(gfxtag!("main menu outside click"));

            // Close the shared main menu.
            sg_root_dismiss
                .lookup_node("/window/content/main_menu_layer")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_visible", false)
                .unwrap();

            // Deactivate this wallet-side catcher.
            sg_root_dismiss
                .lookup_node("/window/content/wallet/main_menu_dismiss_btn")
                .unwrap()
                .set_property_bool(atom, Role::App, "is_active", false)
                .unwrap();
        }
    });
    app.tasks.lock().push(listen_dismiss);
    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    wallet_layer.link(node);

    // Show the back button whenever the main wallet screen is hidden,
    // and the main menu button whenever it is shown
    let redraw = app.redraw_trigger.clone();
    let main_is_visible2 = main_is_visible.clone();
    let main_is_visible_sub = main_is_visible.prop().subscribe_modify();
    let listen_main_visible = app.ex.spawn(async move {
        while let Ok(_) = main_is_visible_sub.receive().await {
            let atom = &mut redraw.make_guard(gfxtag!("wallet back button visibility"));
            let visible = !main_is_visible2.get();
            back_bg_is_visible.set(atom, visible);
            back_btn_is_active.set(atom, visible);
            main_menu_bg_is_visible.set(atom, !visible);
            main_menu_btn_is_active.set(atom, !visible);
        }
    });
    app.tasks.lock().push(listen_main_visible);

    create_chat_btn(app, atom, &cc, &main_layer).await;

    let mut y = HEADER_HEIGHT;

    // Balance display: "DRK" label + amount side by side.
    let scale = window_scale.get();
    let drk_layout =
        text::make_layout("DRK", COLOR_CYAN, MAIN_BALANCE_FONTSIZE, 1.0, scale, None, &[]);
    let drk_width = drk_layout.width();

    let node = create_text("wallet_balance_drk");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + TITLE_PADDING).unwrap();
    prop.set_default_f32(2, drk_width).unwrap();
    prop.set_default_f32(3, MAIN_BALANCE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_BALANCE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "DRK").unwrap();
    // Class wiring: the DRK label follows the shared wallet accent token
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_color(&node, "text_color", &theme, "wallet.accent_color").unwrap();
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
    main_layer.link(node);

    let node = create_text("wallet_balance");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X + drk_width + MAIN_BALANCE_TOKEN_SPACING).unwrap();
    prop.set_default_f32(1, y + TITLE_PADDING).unwrap();
    prop.set_default_f32(2, 1000.).unwrap();
    prop.set_default_f32(3, MAIN_BALANCE_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, MAIN_BALANCE_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "0").unwrap();
    // Class wiring: the wallet title follows the shared text token
    wire_color(&node, "text_color", &theme, "text_color").unwrap();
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
    main_layer.link(node);

    let node = create_vector_art("wallet_balance_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, y + 0.5).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, TITLE_PADDING * 2. + MAIN_BALANCE_FONTSIZE + 0.5).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 1).unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0.0157, 0.1569, 0.6],
    );
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_layer.link(node);

    y += TITLE_PADDING * 2. + MAIN_BALANCE_FONTSIZE + 1.;

    create_separator(app, atom, &main_layer, "wallet_balance_separator", &mut y, false).await;

    // Receive button bg
    let node = create_vector_art("receive_btn_bg");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_X).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: the outline follows the shared button token.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&node, "shape", &theme, "wallet.btn_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_layer.link(node);

    // Receive button click handler
    let node = create_button("receive_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_X).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();

    let redraw = app.redraw_trigger.clone();
    let main_is_visible2 = main_is_visible.clone();
    let sg_root = app.sg_root.clone();
    let (slot, recvr) = Slot::new("receive_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while recvr.recv().await.is_ok() {
            let atom = &mut redraw.make_guard(gfxtag!("receive button click"));
            main_is_visible2.set(atom, false);

            let receive_layer =
                sg_root.lookup_node("/window/content/wallet/receive_layer").unwrap();
            receive_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_layer.link(node);

    // Receive label
    let node = create_text("receive_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, PADDING_X).unwrap();
    prop.set_default_f32(1, y + PADDING_X + BUTTON_HEIGHT / 2. - BUTTON_FONTSIZE / 1.8).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BUTTON_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-receive-btn").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    // Class wiring: the receive label follows the shared wallet accent token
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
    main_layer.link(node);

    // Send button bg
    let node = create_vector_art("wallet_send_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("PADDING_X / 2 + w / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, y + PADDING_X).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Class wiring: the outline follows the shared button token.
    let theme = app.sg_root.lookup_node("/theme").unwrap();
    wire_shape(&node, "shape", &theme, "wallet.btn_shape").unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_layer.link(node);

    // Send button click handler
    let node = create_button("wallet_send_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("PADDING_X / 2 + w / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, y + PADDING_X).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();

    let redraw = app.redraw_trigger.clone();
    let sg_root = app.sg_root.clone();
    let main_is_visible3 = main_is_visible.clone();
    let (slot, recvr) = Slot::new("send_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            let atom = &mut redraw.make_guard(gfxtag!("send button click"));
            main_is_visible3.set(atom, false);
            let send_layer =
                sg_root.lookup_node("/window/content/wallet/send_step1_layer").unwrap();
            send_layer.set_property_bool(atom, Role::App, "is_visible", true).unwrap();
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    main_layer.link(node);

    // Send label
    let node = create_text("wallet_send_label");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("PADDING_X / 2 + w / 2").unwrap();
    prop.set_default_expr(0, code).unwrap();
    prop.set_default_f32(1, y + PADDING_X + BUTTON_HEIGHT / 2. - BUTTON_FONTSIZE / 1.8).unwrap();
    let code = cc.compile("w / 2 - PADDING_X * 1.5").unwrap();
    prop.set_default_expr(2, code).unwrap();
    prop.set_default_f32(3, BUTTON_HEIGHT).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, BUTTON_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-send-btn").unwrap();
    node.set_property_enum(atom, Role::App, "text_align", "center").unwrap();
    // Class wiring: the send label follows the shared wallet accent token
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
    main_layer.link(node);

    y += PADDING_X * 2. + BUTTON_HEIGHT + 1.;

    create_separator(app, atom, &main_layer, "wallet_buttons_separator", &mut y, false).await;

    create_title(
        app,
        atom,
        &main_layer,
        &window_scale,
        i18n_fish,
        "tokens_label",
        "wallet-tokens-title",
        &mut y,
    )
    .await;

    let mut cc = expr::Compiler::new();
    cc.add_const_f32("PADDING_X", PADDING_X);
    cc.add_const_f32("TOKENS_Y", y);

    let tokens_table = create_tokentable("tokens_table");
    let prop = tokens_table.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    let code = cc.compile("TOKENS_Y").unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();
    tokens_table.get_property("font_size").unwrap().set_default_f32(0, BASE_FONTSIZE).unwrap();
    tokens_table.get_property("padding_x").unwrap().set_default_f32(0, PADDING_X).unwrap();
    tokens_table.get_property("padding_y").unwrap().set_default_f32(0, PADDING_Y).unwrap();
    tokens_table.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    tokens_table.set_property_u32(atom, Role::App, "priority", 0).unwrap();

    // Class wiring: the token table follows the shared wallet text token,
    // and its row separators the shared separator shape token.
    wire_color(&tokens_table, "text_color", &theme, "wallet.text_color").unwrap();
    wire_shape(&tokens_table, "separator_shape", &theme, "separator_shape").unwrap();

    let tokens_table = tokens_table
        .setup(|me| TokenTable::new(me, app.renderer.clone(), app.redraw_trigger.clone()))
        .await;
    main_layer.link(tokens_table.clone());

    main_layer
}

async fn create_chat_btn(
    app: &App,
    atom: &mut PropertyAtomicGuard,
    cc: &expr::Compiler,
    parent: &SceneNodePtr,
) {
    let node = create_vector_art("chat_btn_shape");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile(format!("w - {CHAT_BTN_SIZE}/2 - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile(format!("h - {CHAT_BTN_SIZE}/2 - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, CHAT_BTN_SIZE).unwrap();
    prop.set_default_f32(3, CHAT_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    node.get_property("scale").unwrap().set_default_f32(0, CHAT_BTN_LOGO_SCALE).unwrap();
    let mut shape = shape::create_netlogo1([0., 0.94, 1., 1.]);
    shape.join(shape::create_netlogo2([0., 0.94, 1., 1.]));
    shape.join(shape::create_netlogo3([0., 0.94, 1., 1.]));
    let prop = node.get_property("shape").unwrap();
    prop.set_default_shape(0, shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    parent.link(node);

    let node = create_button("chat_btn");
    node.set_property_bool(atom, Role::App, "is_active", true).unwrap();
    // The button floats above the tokens table (priority 0), whose
    // rect spans the rest of the layer — it must be hit-tested first.
    node.set_property_u32(atom, Role::App, "priority", 1).unwrap();
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile(format!("w - {CHAT_BTN_SIZE} - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile(format!("h - {CHAT_BTN_SIZE} - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, CHAT_BTN_SIZE).unwrap();
    prop.set_default_f32(3, CHAT_BTN_SIZE).unwrap();

    let sg_root = app.sg_root.clone();
    let redraw = app.redraw_trigger.clone();
    let menu_is_visible = PropertyBool::wrap(
        &sg_root.lookup_node("/window/content/chat").unwrap(),
        Role::App,
        "is_visible",
        0,
    )
    .unwrap();
    let wallet_is_visible = PropertyBool::wrap(
        &sg_root.lookup_node("/window/content/wallet").unwrap(),
        Role::App,
        "is_visible",
        0,
    )
    .unwrap();
    let (slot, recvr) = Slot::new("chat_btn_clicked");
    node.register("click", slot).unwrap();
    let listen_click = app.ex.spawn(async move {
        while let Ok(_) = recvr.recv().await {
            info!(target: "app::wallet", "clicked back from wallet");
            let atom = &mut redraw.make_guard(gfxtag!("wallet goback action"));
            wallet_is_visible.set(atom, false);
            menu_is_visible.set(atom, true);
        }
    });
    app.tasks.lock().push(listen_click);

    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    parent.link(node);
}

/// Build the feed header into `parent`: a channels "#" glyph with a
/// "CHAT" label on the left, a chevron arrow on the right (pointing
/// down in the expanded layer, up in the rolled strip), and the full-header `hide_feed` toggle button
/// (returned; the caller wires its click — expansion vs. rolling
/// depends on which layer this is). The header band's background is
/// part of the layer's `bg` shape, not a node of its own.
async fn make_feed_header(
    app: &App,
    parent: &SceneNodePtr,
    cc: &expr::Compiler,
    theme: &SceneNodePtr,
    window_scale: &PropertyFloat32,
    i18n_fish: &I18nBabelFish,
    arrow_up: bool,
) -> crate::error::Result<SceneNodePtr> {
    let atom = &mut PropertyAtomicGuard::none();

    // "CHAT" label on the left, vertically centered, nudged right of
    // the channels icon.
    let node = create_text("feed_label");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, FEED_LABEL_X).unwrap();
    prop.set_default_f32(1, (FEED_HEADER_HEIGHT - FEED_HEADER_FONTSIZE) / 2.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_f32(3, FEED_HEADER_FONTSIZE).unwrap();
    node.get_property("font_size").unwrap().set_default_f32(0, FEED_HEADER_FONTSIZE).unwrap();
    node.set_property_str(atom, Role::App, "text", "wallet-chat-btn").unwrap();
    wire_color(&node, "text_color", theme, "text_color")?;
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
    parent.link(node);

    // Channels "#" glyph before the "CHAT" label, same construction as
    // the channel config screen's tab icon.
    let node = create_vector_art("feed_channels_icon");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, FEED_CHANNELS_ICON_X).unwrap();
    prop.set_default_f32(1, FEED_CHANNELS_ICON_Y).unwrap();
    prop.set_default_f32(2, FEED_CHANNELS_ICON_SCALE).unwrap();
    prop.set_default_f32(3, FEED_CHANNELS_ICON_SCALE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    let shape = shape::create_channels_icon(COLOR_MINT).scaled(FEED_CHANNELS_ICON_SCALE);
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    parent.link(node);

    // Down arrow on the right, vertically centered.
    let node = create_vector_art("feed_arrow");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile("w - FEED_ARROW_SCALE - FEED_HEADER_PAD")?;
    prop.set_default_expr(0, code)?;
    prop.set_default_f32(1, FEED_ARROW_Y)?;
    prop.set_default_f32(2, FEED_ARROW_SCALE)?;
    prop.set_default_f32(3, FEED_ARROW_SCALE)?;
    node.set_property_u32(atom, Role::App, "z_index", 2).unwrap();
    // Chevron arrow: two lines from the apex to the wings; the rolled
    // strip flips the y values so it points up. Native space is ~30
    // units wide; scaled to FEED_ARROW_SCALE.
    let (apex, left, right) = if arrow_up {
        (Point::new(-0., -12.), Point::new(-15., 7.5), Point::new(15., 7.5))
    } else {
        (Point::new(-0., 12.), Point::new(-15., -7.5), Point::new(15., -7.5))
    };
    let mut shape = VectorShape::new();
    shape.add_line(apex, left, 1., rgba!(0x00F0FFff));
    shape.add_line(apex, right, 1., rgba!(0x00F0FFff));
    let shape = shape.scaled(FEED_ARROW_SCALE / 30.);
    node.set_property_shape(atom, Role::App, "shape", shape)?;
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    parent.link(node);

    // The toggle button covers the entire header. Priority above the
    // chatview (0) so header taps don't reach the feed view beneath.
    let node = create_button("hide_feed");
    node.set_property_bool(atom, Role::App, "is_active", true)?;
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.)?;
    prop.set_default_f32(1, 0.)?;
    prop.set_default_expr(2, expr::load_var("w"))?;
    prop.set_default_f32(3, FEED_HEADER_HEIGHT)?;
    node.set_property_u32(atom, Role::App, "z_index", 3)?;
    node.set_property_u32(atom, Role::App, "priority", 1)?;
    let node =
        node.setup(|me| Button::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    parent.link(node.clone());

    Ok(node)
}
