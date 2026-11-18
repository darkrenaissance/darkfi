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

//! The `scifi` theme: the cyan-token look, king video background,
//! first-run scramble splash, and the netstatus overlay fade — the
//! shipped dark.fi app look, extracted from the schema (task 7.1).
//!
//! Everything here goes through the `ThemeCtx`, so unload restores the
//! minimal baseline for every touched property, removes journaled
//! dependency edges, cancels the fade watcher and the splash hide task,
//! and unlinks the video/splash/token nodes — atomically, as one batch.

use darkfi::system::msleep;
use indoc::indoc;
use std::sync::Arc;

use crate::{
    app::{
        node::{create_vector_art, create_video},
        schema::{
            chat::ui_consts::{
                BACKARROW_BG_W as CHAT_BACKARROW_BG_W, BACKARROW_SCALE as CHAT_BACKARROW_SCALE,
                BACKARROW_X as CHAT_BACKARROW_X, BACKARROW_Y as CHAT_BACKARROW_Y, CHATEDIT_HEIGHT,
            },
            menu::{
                channel::ui_consts::{
                    BACKARROW_BG_W as CHANNEL_BACKARROW_BG_W,
                    BACKARROW_SCALE as CHANNEL_BACKARROW_SCALE, BACKARROW_X as CHANNEL_BACKARROW_X,
                    BACKARROW_Y as CHANNEL_BACKARROW_Y, BACK_SEP_W,
                    HEADER_HEIGHT as CHANNEL_HEADER_HEIGHT,
                },
                contact::ui_consts::{
                    BACKARROW_BG_W as CONTACT_BACKARROW_BG_W,
                    BACKARROW_SCALE as CONTACT_BACKARROW_SCALE, BACKARROW_X as CONTACT_BACKARROW_X,
                    BACKARROW_Y as CONTACT_BACKARROW_Y, HEADER_HEIGHT as CONTACT_HEADER_HEIGHT,
                },
            },
            settings::ui_consts::{
                BACKARROW_BG_W as SETTINGS_BACKARROW_BG_W,
                BACKARROW_SCALE as SETTINGS_BACKARROW_SCALE, BACKARROW_X as SETTINGS_BACKARROW_X,
                BACKARROW_Y as SETTINGS_BACKARROW_Y, INFO_BORDER_W, SETTING_LABEL_LINESPACE,
            },
            wallet::data::{
                AMOUNT_FONTSIZE as WALLET_AMOUNT_FONTSIZE, BACKARROW_BG_W as WALLET_BACKARROW_BG_W,
                BACKARROW_SCALE as WALLET_BACKARROW_SCALE, BACKARROW_X as WALLET_BACKARROW_X,
                BACKARROW_Y as WALLET_BACKARROW_Y, BASE_FONTSIZE as WALLET_BASE_FONTSIZE,
                CHAT_BTN_MARGIN, CHAT_BTN_MARGIN as WALLET_CHAT_BTN_MARGIN, CHAT_BTN_SIZE,
                CHAT_BTN_SIZE as WALLET_CHAT_BTN_SIZE, FEED_HEADER_HEIGHT,
                HEADER_HEIGHT as WALLET_HEADER_HEIGHT,
            },
            MAIN_MENU_HEADER_HEIGHT, VID_ASPECT_RATIO, VID_PATH,
        },
    },
    error::{Error, Result},
    expr::{self, Compiler},
    gfx::{gfxtag, Point},
    mesh::rgba,
    prop::{
        Property, PropertyAtomicGuard, PropertyPermission, PropertySubType, PropertyType,
        PropertyValue, Role,
    },
    scene::{SceneNode, SceneNodeType},
    shape,
    theme::{Theme, ThemeCtx},
    ui::{VectorArt, VectorShape, Video},
};

pub struct ScifiTheme;

#[async_trait::async_trait]
impl Theme for ScifiTheme {
    fn name(&self) -> &'static str {
        "scifi"
    }

    async fn apply(&self, ctx: &ThemeCtx) -> Result<()> {
        scifi_apply(ctx).await
    }
}

/// scifi's private token vocabulary (design D6): exists only while the
/// theme is applied, referenced from theme-installed vals expressions
/// and journaled overrides — never from schema defaults.
fn private_token_props() -> Vec<Property> {
    let mut label_glow = Property::new(
        "label_glow",
        PropertyType::Float32,
        PropertySubType::Color,
        PropertyPermission { read: Role::ALL, write: Role::Theme },
    );
    label_glow.set_array_len(4);
    label_glow.set_defaults_f32(vec![0.47, 1., 0.75, 1.]).unwrap();

    vec![label_glow]
}

async fn scifi_apply(ctx: &ThemeCtx) -> Result<()> {
    let app = ctx.app().unwrap();
    let atom = &mut PropertyAtomicGuard::none();

    let cc = Compiler::new();

    // ------------------------------------------------------------------
    // 1. Shared token values: the cyan palette over the minimal baseline
    // ------------------------------------------------------------------
    let tokens: &[(&str, [f32; 4])] = &[
        ("text_color", [1., 1., 1., 1.]),
        ("edit.text_color", [1., 1., 1., 1.]),
        ("edit.hi_bg_color", [0., 0.27, 0.22, 1.]),
        ("edit.text_hi_color", [0.44, 0.96, 1., 1.]),
        ("edit.cursor_color", [0.816, 0.627, 1., 1.]),
        ("edit.action_fg_color", [0., 0.94, 1., 1.]),
        ("edit.action_bg_color", [0.1, 0.1, 0.1, 0.9]),
        ("menu.bg_color", [0., 0., 0., 0.5]),
        //("menu.role1_color", [0.36, 1., 0.51, 1.]),
        //("menu.role2_color", [0.56, 0.61, 1., 1.]),
        ("chatview.timestamp_color", [0.407, 0.604, 0.647, 1.]),
        ("chatview.channel_color", [0., 0.941, 1., 1.]),
        ("chatview.text_color", [1., 1., 1., 1.]),
        ("chatview.hi_bg_color", [0., 0.2, 0.2, 1.]),
        ("chatview.action_text_color", [0.5, 0.25, 0.75, 1.]),
        ("chatview.url_text_color", [0., 0.94, 1., 1.]),
        ("chatview.highlight_text_color", [0.91, 0.57, 0.49, 1.]),
        ("chatview.mention_text_color", [0.816, 0.627, 1., 1.]),
        ("wallet.text_color", [1., 1., 1., 1.]),
        ("wallet.title_color", [0.6471, 0.8667, 0.8157, 1.]),
        ("wallet.label_color", [0.6902, 1., 1., 1.]),
        ("wallet.accent_color", [0., 1., 1., 1.]),
        ("wallet.value_color", [0.5451, 1., 1., 1.]),
        ("wallet.muted_color", [0.3686, 0.6, 0.5451, 1.]),
        ("wallet.recipient_color", [0.3647, 1., 0.6941, 1.]),
        ("wallet.tx_status_recipient_color", [0., 1., 0.6392, 1.]),
        ("wallet.tx_status_value_color", [0.5451, 1., 1., 1.]),
        ("wallet.fee_label_color", [1., 1., 1., 1.]),
        ("wallet.fee_value_color", [0.8157, 0.6275, 1., 1.]),
    ];
    for (name, val) in tokens {
        ctx.set_shared_token_color(atom, name, *val)?;
    }

    // ------------------------------------------------------------------
    // 2. Private tokens under /theme/scifi
    // ------------------------------------------------------------------
    let token_child = ctx.create_token_child("scifi", private_token_props())?;
    let label_glow = token_child.get_property("label_glow").unwrap();

    // Private-token proof: the netstatus overlay's P2P/OUTBOUND labels
    // follow `label_glow` through journaled edges (removed on unload).
    for label in ["p2p_label", "outbound_label"] {
        let node = ctx
            .sg_root()
            .lookup_node(&format!("/window/content/chat/netstatus_overlay/{label}"))
            .unwrap();
        let Some(prop) = node.get_property("text_color") else { continue };
        for i in 0..4 {
            let local = format!("th_label_glow_{i}");
            ctx.depend_journaled(&prop, &label_glow, i, local.clone());
            // The vals expression is installed AND journaled in one
            // operation: unload unsets it, restoring the schema default.
            ctx.set_touched(
                atom,
                &prop,
                i,
                PropertyValue::SExpr(std::sync::Arc::new(expr::load_var(&local))),
            )?;
        }
    }

    // ------------------------------------------------------------------
    // 3. Factory-scrubbed one-offs restored as touched vals: the
    //    "Copied link" overlay foreground (cyan in the shipped look).
    //    Baked vector-art shapes (netstatus icons, overlay panel, menu
    //    header, editbox bg, wallet logos, emoji icon) keep their
    //    original colors in the schema by design (non-goal: shape
    //    internals are not tokenizable), so minimal renders them too.
    // ------------------------------------------------------------------
    if let Some(privmsg_node) =
        ctx.sg_root().lookup_node("/window/content/chat/main_chat_layer/content/chatty/privmsg")
    {
        if let Some(prop) = privmsg_node.get_property("url_copy_fg_color") {
            ctx.set_touched_color(atom, &prop, [0., 0.94, 1., 1.])?;
        }
    }

    // Wallet title bg gradient
    let mut title_bg = VectorShape::new();
    title_bg.add_smooth_vertical_gradient(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0.9059, 0.9216, 0.20],
        [0., 0.8784, 1., 0.],
        8,
        0.2,
    );
    ctx.set_shared_token_shape(atom, "wallet.title_shape", title_bg)?;

    // Recipient input: add radial glow
    let node = ctx
        .sg_root()
        .lookup_node("/window/content/wallet/send_step2_layer/send_recipient_input_outline")
        .unwrap();
    let prop = node.get_property("shape").unwrap();
    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0.0902, 0.1333, 0.1333, 0.60],
    );
    shape.add_radial_glow(
        cc.compile("w / 2").unwrap(),
        expr::load_var("h"),
        cc.compile("w * 1.2").unwrap(),
        cc.compile("h / 2").unwrap(),
        8,
        std::f32::consts::PI,
        2. * std::f32::consts::PI,
        [0.3, 0.5, 1., 0.25],
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        1.,
        [0.2, 0.2745, 0.2784, 1.],
    );
    ctx.set_touched(atom, &prop, 0, PropertyValue::VectorShape(Arc::new(shape)))?;

    // ------------------------------------------------------------------
    // 4. King video background (tracked structural node, reserved low
    //    z band under /window/content) plus the full-screen fade meshes
    //    darkening it behind the chat
    // ------------------------------------------------------------------
    king_video_node(ctx).await;
    bg_fade_node(ctx, "/window/content/chat/main_chat_layer", "bg").await?;

    // Feed bg on the main wallet screen
    ctx.set_shared_token_shape(atom, "wallet.feed_bg_shape", {
        let mut shape = VectorShape::new();
        shape.add_filled_box(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::load_var("h"),
            rgba!(0x14212499),
        );
        shape.add_smooth_vertical_gradient(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::const_f32(FEED_HEADER_HEIGHT),
            rgba!(0x0b4237ff),
            rgba!(0x0c1d20ff),
            8,
            0.2,
        );
        shape
    })?;
    ctx.set_shared_token_shape(
        atom,
        "wallet.feed_border_shape",
        shape::create_outline_box(rgba!(0x00F0FFff)),
    )?;
    for path in [
        "/window/content/wallet/main_layer/feed_layer",
        "/window/content/wallet/main_layer/feed_rolled_layer",
    ] {
        let Some(layer) = ctx.sg_root().lookup_node(path) else { continue };
        if let Some(node) = layer.lookup_node("/feed_label") {
            let prop = node.get_property("text_color").unwrap();
            ctx.set_touched_color(atom, &prop, rgba!(0x77FFBEff))?;
        }
    }

    ctx.set_shared_token_shape(atom, "settings.info_overlay_shape", {
        let mut shape = VectorShape::new();
        shape.add_filled_box(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::load_var("h"),
            rgba!(0x001A1AB3),
        );
        shape.add_outline(
            expr::const_f32(0.),
            expr::const_f32(0.),
            expr::load_var("w"),
            expr::load_var("h"),
            INFO_BORDER_W,
            rgba!(0x00F0FFff),
        );
        shape
    })?;

    // Bg for wallet btn to navigate to chat screen
    let node = create_vector_art("chat_btn_bg");
    let prop = node.get_property("rect").unwrap();
    let code = cc.compile(format!("w - {CHAT_BTN_SIZE} - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(0, code).unwrap();
    let code = cc.compile(format!("h - {CHAT_BTN_SIZE} - {CHAT_BTN_MARGIN}")).unwrap();
    prop.set_default_expr(1, code).unwrap();
    prop.set_default_f32(2, WALLET_CHAT_BTN_SIZE).unwrap();
    prop.set_default_f32(3, WALLET_CHAT_BTN_SIZE).unwrap();
    node.set_property_u32(atom, Role::App, "z_index", 3).unwrap();
    let mut shape = VectorShape::new();

    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [0., 0.098, 0.098, 1.],
    );
    shape.add_outline(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        1.,
        [0.2, 0.2745, 0.2784, 1.],
    );
    node.set_property_shape(atom, Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    let parent = ctx.sg_root().lookup_node("/window/content/wallet/main_layer").unwrap();
    ctx.link_tracked(&parent, node);

    // The shared header keeps the schema's black band and bottom
    // separator, but swaps the minimal monotone fade for the original
    // scifi fade: dark green over black fading out through cyan.
    // Journaled so unload reverts to the schema default.
    let node = ctx.sg_root().lookup_node("/window/content/header_bg").unwrap();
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
        [0., 0.17, 0.18, 0.5],
        [0., 0.88, 1., 0.],
        8,
        0.2,
    );
    let prop = node.get_property("shape").unwrap();
    ctx.set_touched(atom, &prop, 0, PropertyValue::VectorShape(std::sync::Arc::new(shape)))?;

    // ------------------------------------------------------------------
    // 5. Back button square bgs: the pre-theme toolbar square (dark
    //    teal fill + cyan separator) behind every back arrow, drawn
    //    into the screens' existing back button bg nodes — the node
    //    names and paths stay exactly as they were — as journaled
    //    rect+shape overrides, so unload restores the arrow-only
    //    schema defaults.
    // ------------------------------------------------------------------
    back_btn_square(
        ctx,
        "/window/content/chat/main_chat_layer/back_btn_bg",
        CHAT_BACKARROW_BG_W,
        CHATEDIT_HEIGHT,
        CHAT_BACKARROW_X,
        CHAT_BACKARROW_Y,
        CHAT_BACKARROW_SCALE,
    )?;
    back_btn_square(
        ctx,
        "/window/content/chat/contact_screen_layer/back_btn_bg",
        CONTACT_BACKARROW_BG_W,
        CONTACT_HEADER_HEIGHT,
        CONTACT_BACKARROW_X,
        CONTACT_BACKARROW_Y,
        CONTACT_BACKARROW_SCALE,
    )?;
    back_btn_square(
        ctx,
        "/window/content/chat/channel_screen_layer/back_btn_bg",
        CHANNEL_BACKARROW_BG_W,
        CHANNEL_HEADER_HEIGHT,
        CHANNEL_BACKARROW_X,
        CHANNEL_BACKARROW_Y,
        CHANNEL_BACKARROW_SCALE,
    )?;
    back_btn_square(
        ctx,
        "/window/content/wallet/wallet_back_btn_bg",
        WALLET_BACKARROW_BG_W,
        WALLET_HEADER_HEIGHT,
        WALLET_BACKARROW_X,
        WALLET_BACKARROW_Y,
        WALLET_BACKARROW_SCALE,
    )?;
    back_btn_square(
        ctx,
        "/window/content/settings_layer/back_btn_bg",
        SETTINGS_BACKARROW_BG_W,
        SETTING_LABEL_LINESPACE,
        SETTINGS_BACKARROW_X,
        SETTINGS_BACKARROW_Y,
        SETTINGS_BACKARROW_SCALE,
    )?;

    // ------------------------------------------------------------------
    // 6. First-run scramble splash (theme content, design D12)
    // ------------------------------------------------------------------

    // ------------------------------------------------------------------
    // 7. Netstatus overlay fade: watch is_visible, animate alpha via
    //    the ctx (touched-set dedups the per-step journal entries).
    //    Replaces the in-handler fade from the reconnect click handler.
    // ------------------------------------------------------------------
    let overlay = ctx.sg_root().lookup_node("/window/content/chat/netstatus_overlay").unwrap();
    let is_visible = overlay.get_property("is_visible").unwrap();
    let alpha = overlay.get_property("alpha").unwrap();
    let sub = is_visible.subscribe_modify();
    let redraw = ctx.redraw().clone();
    let ctx2 = ThemeCtx::clone_shallow(ctx);
    let fade_task = app.ex.spawn(async move {
        loop {
            let Ok((_, _, guard)) = sub.receive().await else { break };
            drop(guard);
            if !is_visible.get_bool(0).unwrap_or(false) {
                continue;
            }
            let steps = 50;
            // Start from fully transparent so the fade begins hidden
            {
                let atom0 = &mut redraw.make_guard(gfxtag!("netstatus overlay fade"));
                let _ = ctx2.set_touched(atom0, &alpha, 0, PropertyValue::Float32(0.));
            }
            for i in 1..=steps {
                msleep(1000 / steps as u64).await;
                let atom = &mut redraw.make_guard(gfxtag!("netstatus overlay fade"));
                if let Err(e) = ctx2.set_touched(
                    atom,
                    &alpha,
                    0,
                    PropertyValue::Float32(i as f32 / steps as f32),
                ) {
                    tracing::error!(target: "theme::scifi", "fade write failed: {e}");
                    break;
                }
            }
        }
    });
    ctx.push_task(&token_child, fade_task);

    Ok(())
}

/// The scifi back button square: the pre-theme toolbar square (dark
/// teal fill, cyan separator on its right edge) with the back arrow
/// drawn into the screen's existing back button bg node. The rect and
/// shape are overridden as journaled vals, so unload restores the
/// arrow-only schema defaults.
fn back_btn_square(
    ctx: &ThemeCtx,
    node_path: &str,
    bg_w: f32,
    height: f32,
    arrow_x: f32,
    arrow_y: f32,
    arrow_scale: f32,
) -> Result<()> {
    let node = ctx.sg_root().lookup_node(node_path).unwrap();
    let atom = &mut PropertyAtomicGuard::none();

    let rect = node.get_property("rect").unwrap();
    ctx.set_touched(atom, &rect, 0, PropertyValue::Float32(0.))?;
    ctx.set_touched(atom, &rect, 1, PropertyValue::Float32(0.))?;
    ctx.set_touched(atom, &rect, 2, PropertyValue::Float32(bg_w + BACK_SEP_W))?;
    ctx.set_touched(atom, &rect, 3, PropertyValue::Float32(height))?;

    let mut shape = VectorShape::new();
    shape.add_filled_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::const_f32(bg_w),
        expr::load_var("h"),
        [0.0, 0.106, 0.114, 1.0],
    );
    shape.add_filled_box(
        expr::const_f32(bg_w),
        expr::const_f32(0.),
        expr::const_f32(bg_w + BACK_SEP_W),
        expr::load_var("h"),
        [0.41, 0.6, 0.65, 1.],
    );
    shape.join(
        shape::create_back_arrow([0., 1., 1., 1.])
            .scaled(arrow_scale)
            .offset(Point::new(arrow_x, arrow_y)),
    );
    let prop = node.get_property("shape").unwrap();
    ctx.set_touched(atom, &prop, 0, PropertyValue::VectorShape(std::sync::Arc::new(shape)))?;
    Ok(())
}

/// The king video background, as a tracked structural node.
async fn king_video_node(ctx: &ThemeCtx) {
    let app = ctx.app().unwrap();
    let content = ctx.sg_root().lookup_node("/window/content").unwrap();

    let mut cc = Compiler::new();
    let node = create_video("king");
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, 0.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    prop.set_default_expr(3, expr::load_var("h")).unwrap();

    cc.add_const_f32("R", VID_ASPECT_RATIO);
    let prop = node.get_property("uv").unwrap();
    #[rustfmt::skip]
    let code = cc.compile(indoc! {"
        r = w / h;
        if r < R { 0.5 - (r / (2 * R)) } else { 0 }
    "}).unwrap();
    prop.set_default_expr(0, code).unwrap();
    #[rustfmt::skip]
    let code = cc.compile(indoc! {"
        r = w / h;
        if r < R { 0 } else { 0.5 - (R / (2 * r)) }
    "}).unwrap();
    prop.set_default_expr(1, code).unwrap();
    #[rustfmt::skip]
    let code = cc.compile(indoc! {"
        r = w / h;
        if r < R { r / R } else { 1 }
    "}).unwrap();
    prop.set_default_expr(2, code).unwrap();
    #[rustfmt::skip]
    let code = cc.compile(indoc! {"
        r = w / h;
        if r < R { 1 } else { R / r }
    "}).unwrap();
    prop.set_default_expr(3, code).unwrap();

    node.set_property_str(&mut PropertyAtomicGuard::none(), Role::App, "path", VID_PATH).unwrap();
    node.set_property_u32(&mut PropertyAtomicGuard::none(), Role::App, "z_index", 0).unwrap();
    let node = node
        .setup(|me| {
            Video::new(me, app.renderer.clone(), app.redraw_trigger.clone(), app.ex.clone())
        })
        .await;
    ctx.link_tracked(&content, node);
}

/// The fade mesh below the shared header, darkening the king video behind a screen.
async fn bg_fade_node(ctx: &ThemeCtx, parent_path: &str, name: &str) -> Result<()> {
    let Some(app) = ctx.app() else { return Err(Error::ThemeNotFound) };
    let parent = ctx.sg_root().lookup_node(parent_path).ok_or(Error::NodeNotFound)?;

    let node = create_vector_art(name);
    let prop = node.get_property("rect").unwrap();
    prop.set_default_f32(0, 0.).unwrap();
    prop.set_default_f32(1, MAIN_MENU_HEADER_HEIGHT + 1.).unwrap();
    prop.set_default_expr(2, expr::load_var("w")).unwrap();
    let cc = Compiler::new();
    prop.set_default_expr(3, cc.compile(format!("h - {MAIN_MENU_HEADER_HEIGHT} - 1")).unwrap())
        .unwrap();
    node.set_property_u32(&mut PropertyAtomicGuard::none(), Role::App, "z_index", 0).unwrap();
    let mut shape = VectorShape::new();
    shape.add_gradient_box(
        expr::const_f32(0.),
        expr::const_f32(0.),
        expr::load_var("w"),
        expr::load_var("h"),
        [[0., 0., 0., 0.5], [0., 0., 0., 0.5], [0., 0., 0., 0.5], [0., 0., 0., 0.8]],
    );
    node.set_property_shape(&mut PropertyAtomicGuard::none(), Role::App, "shape", shape).unwrap();
    let node =
        node.setup(|me| VectorArt::new(me, app.renderer.clone(), app.redraw_trigger.clone())).await;
    ctx.link_tracked(&parent, node);
    Ok(())
}
