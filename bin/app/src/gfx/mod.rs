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

use darkfi_serial::{
    async_trait, AsyncEncodable, AsyncWrite, Decodable, Encodable, FutAsyncWriteExt,
    SerialDecodable, SerialEncodable, VarInt,
};
#[cfg(target_os = "android")]
use miniquad::native::egl::{
    self, EGLConfig, EGLint, LibEgl, EGL_BLUE_SIZE, EGL_DEPTH_SIZE, EGL_GREEN_SIZE, EGL_RED_SIZE,
    EGL_SAMPLES, EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
};
use miniquad::{
    conf, window, Bindings, BufferSource, BufferType, BufferUsage, EventHandler, KeyCode, KeyMods,
    MouseButton, PassAction, Pipeline, RenderPass, RenderingBackend, TextureFormat, TextureKind,
    TextureParams, TextureWrap, TouchPhase, UniformType,
};
#[cfg(target_os = "android")]
use std::ptr::null_mut;
use std::{
    collections::HashMap,
    fs::File,
    io::{Cursor, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc, OnceLock,
    },
};

pub mod anim;
use anim::{Frame as AnimFrame, GfxSeqAnim};
mod api;
pub use api::{
    EpochIndex, GraphicsMethod, ManagedBuffer, ManagedBufferPtr, ManagedSeqAnim, ManagedSeqAnimPtr,
    ManagedTexture, ManagedTexturePtr, RenderApi, Renderer,
};
mod epoch_cache;
pub use epoch_cache::{EpochCache, EpochTracker};
mod ev;
pub use ev::{
    GraphicsEventCharSub, GraphicsEventKeyDownSub, GraphicsEventKeyUpSub,
    GraphicsEventMouseButtonDownSub, GraphicsEventMouseButtonUpSub, GraphicsEventMouseMoveSub,
    GraphicsEventMouseWheelSub, GraphicsEventPublisher, GraphicsEventPublisherPtr,
    GraphicsEventResizeSub,
};
mod favico;
mod prune;
use prune::PruneMethodHeap;
mod linalg;
pub use linalg::{Dimension, Point, Rectangle, RectangleUnion, Segment, Vector};
mod shader;

use crate::{
    prop::PropertyAtomicGuard,
    scene::{Pimpl, SceneNodePtr},
    GOD,
};

// This is very noisy so suppress output by default
const DEBUG_RENDER: bool = false;
#[cfg(feature = "enable-debug-gfxapi")]
const DEBUG_GFXAPI: bool = true;
#[cfg(not(feature = "enable-debug-gfxapi"))]
const DEBUG_GFXAPI: bool = false;

#[macro_export]
macro_rules! gfxtag {
    ($s:expr) => {{
        Some($s)
    }};
}
pub use crate::gfxtag;

pub type DebugTag = Option<&'static str>;

macro_rules! d { ($($arg:tt)*) => { debug!(target: "gfx", $($arg)*); } }
macro_rules! t { ($($arg:tt)*) => { trace!(target: "gfx", $($arg)*); } }

#[cfg(target_os = "android")]
pub fn get_window_size_filename() -> PathBuf {
    crate::android::get_appdata_path().join("window_size")
}
#[cfg(not(target_os = "android"))]
pub fn get_window_size_filename() -> PathBuf {
    dirs::cache_dir().unwrap().join("darkfi/app/window_size")
}

#[derive(Clone, Debug, SerialEncodable, SerialDecodable)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}

impl Vertex {
    pub fn pos(&self) -> Point {
        self.pos.into()
    }
    pub fn set_pos(&mut self, pos: &Point) {
        self.pos = pos.as_arr();
    }
}

pub type TextureId = u32;
pub type BufferId = u32;
pub type AnimId = u32;

#[derive(Clone, Debug)]
pub struct DrawMesh {
    pub vertex_buffer: ManagedBufferPtr,
    pub index_buffer: ManagedBufferPtr,
    pub textures: Option<Vec<ManagedTexturePtr>>,
    pub num_elements: i32,
}

impl DrawMesh {
    fn compile(
        self,
        textures: &HashMap<TextureId, miniquad::TextureId>,
        buffers: &HashMap<BufferId, miniquad::BufferId>,
        debug_str: &'static str,
    ) -> GfxDrawMesh {
        let _buffers_keep_alive = [self.vertex_buffer, self.index_buffer];

        let textures = match self.textures {
            Some(gfx_textures) => {
                let mut compiled = Vec::with_capacity(gfx_textures.len());
                for gfx_texture in gfx_textures {
                    compiled.push(Self::get_texture(textures, gfx_texture, debug_str));
                }
                Some(compiled)
            }
            None => None,
        };

        GfxDrawMesh {
            vertex_buffer: Self::get_buffer(buffers, &_buffers_keep_alive[0], debug_str),
            index_buffer: Self::get_buffer(buffers, &_buffers_keep_alive[1], debug_str),
            _buffers_keep_alive,
            textures,
            num_elements: self.num_elements,
        }
    }

    fn get_texture(
        textures: &HashMap<TextureId, miniquad::TextureId>,
        gfx_texture: ManagedTexturePtr,
        debug_str: &'static str,
    ) -> (ManagedTexturePtr, miniquad::TextureId) {
        let gfx_texture_id = gfx_texture.id;

        let Some(_mq_texture_id) = textures.get(&gfx_texture_id) else {
            panic!(
                "Missing texture ID={gfx_texture_id} tag={:?} epoch={} debug={debug_str}",
                gfx_texture.tag, gfx_texture.epoch
            )
        };

        (gfx_texture, textures[&gfx_texture_id])
    }

    fn get_buffer(
        buffers: &HashMap<BufferId, miniquad::BufferId>,
        gfx_buffer: &ManagedBufferPtr,
        debug_str: &'static str,
    ) -> miniquad::BufferId {
        let Some(mq_buffer_id) = buffers.get(&gfx_buffer.id) else {
            panic!(
                "Missing buffer ID={} tag={:?} epoch={} debug={debug_str}",
                gfx_buffer.id, gfx_buffer.tag, gfx_buffer.epoch
            )
        };
        *mq_buffer_id
    }
}

impl Encodable for DrawMesh {
    fn encode<S: Write>(&self, s: &mut S) -> std::result::Result<usize, std::io::Error> {
        let mut len = 0;
        len += self.vertex_buffer.id.encode(s)?;
        len += self.vertex_buffer.epoch.encode(s)?;
        len += self.vertex_buffer.tag.encode(s)?;
        len += self.vertex_buffer.buftype.encode(s)?;
        len += self.index_buffer.id.encode(s)?;
        len += self.index_buffer.epoch.encode(s)?;
        len += self.index_buffer.tag.encode(s)?;
        len += self.index_buffer.buftype.encode(s)?;
        match &self.textures {
            Some(texs) => {
                len += 1u8.encode(s)?;
                len += VarInt(texs.len() as u64).encode(s)?;
                for t in texs {
                    len += t.id.encode(s)?;
                    len += t.epoch.encode(s)?;
                    len += t.tag.encode(s)?;
                }
            }
            None => {
                len += 0u8.encode(s)?;
            }
        }
        len += self.num_elements.encode(s)?;
        Ok(len)
    }
}

#[derive(Clone, Copy, Debug, SerialEncodable)]
pub enum GraphicPipeline {
    RGB,
    YUV,
}

#[async_trait]
impl AsyncEncodable for DrawMesh {
    async fn encode_async<W: AsyncWrite + Unpin + Send>(
        &self,
        _: &mut W,
    ) -> std::io::Result<usize> {
        Ok(0)
    }
}

#[derive(Debug, Clone)]
pub enum DrawInstruction {
    SetScale(f32),
    SetAlpha(f32),
    Move(Point),
    SetPos(Point),
    ApplyView(Rectangle),
    Draw(DrawMesh),
    Animation(ManagedSeqAnimPtr),
    EnableDebug,
    SetPipeline(GraphicPipeline),
    Overlay(Vec<DrawInstruction>),
}

impl DrawInstruction {
    fn compile(
        self,
        textures: &HashMap<TextureId, miniquad::TextureId>,
        buffers: &HashMap<BufferId, miniquad::BufferId>,
        debug_str: &'static str,
    ) -> GfxDrawInstruction {
        match self {
            Self::SetScale(scale) => GfxDrawInstruction::SetScale(scale),
            Self::SetAlpha(alpha) => GfxDrawInstruction::SetAlpha(alpha),
            Self::Move(off) => GfxDrawInstruction::Move(off),
            Self::SetPos(pos) => GfxDrawInstruction::SetPos(pos),
            Self::ApplyView(view) => GfxDrawInstruction::ApplyView(view),
            Self::Draw(mesh) => {
                GfxDrawInstruction::Draw(mesh.compile(textures, buffers, debug_str))
            }
            Self::Animation(anim) => GfxDrawInstruction::Animation(anim),
            Self::EnableDebug => GfxDrawInstruction::EnableDebug,
            Self::SetPipeline(pipeline) => GfxDrawInstruction::SetPipeline(pipeline),
            Self::Overlay(instrs) => {
                let compiled =
                    instrs.into_iter().map(|i| i.compile(textures, buffers, debug_str)).collect();
                GfxDrawInstruction::Overlay(compiled)
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DrawCall {
    pub instrs: Vec<DrawInstruction>,
    pub dcs: Vec<DcId>,
    pub z_index: u32,
    pub debug_str: &'static str,
}

impl DrawCall {
    pub fn new(
        instrs: Vec<DrawInstruction>,
        dcs: Vec<DcId>,
        z_index: u32,
        debug_str: &'static str,
    ) -> Self {
        Self { instrs, dcs, z_index, debug_str }
    }

    fn compile(
        self,
        textures: &HashMap<TextureId, miniquad::TextureId>,
        buffers: &HashMap<BufferId, miniquad::BufferId>,
    ) -> GfxDrawCall {
        GfxDrawCall {
            instrs: self
                .instrs
                .into_iter()
                .map(|i| i.compile(textures, buffers, self.debug_str))
                .collect(),
            dcs: self.dcs,
            z_index: self.z_index,
        }
    }
}

#[derive(Clone, Debug)]
struct GfxDrawMesh {
    vertex_buffer: miniquad::BufferId,
    index_buffer: miniquad::BufferId,
    /// Keeps the buffers alive for the duration of this draw call
    _buffers_keep_alive: [ManagedBufferPtr; 2],
    textures: Option<Vec<(ManagedTexturePtr, miniquad::TextureId)>>,
    num_elements: i32,
}

#[derive(Debug, Clone)]
enum GfxDrawInstruction {
    SetScale(f32),
    SetAlpha(f32),
    Move(Point),
    SetPos(Point),
    ApplyView(Rectangle),
    Draw(GfxDrawMesh),
    Animation(ManagedSeqAnimPtr),
    EnableDebug,
    SetPipeline(GraphicPipeline),
    Overlay(Vec<GfxDrawInstruction>),
}

#[derive(Clone, Debug)]
struct GfxDrawCall {
    instrs: Vec<GfxDrawInstruction>,
    dcs: Vec<DcId>,
    z_index: u32,
}

struct OverlayDefer {
    scale: f32,
    pos: Point,
    alpha: f32,
    instrs: Vec<GfxDrawInstruction>,
}

struct RenderContext<'a> {
    ctx: &'a mut Box<dyn RenderingBackend>,
    draw_calls: &'a HashMap<DcId, GfxDrawCall>,
    uniforms_data: [u8; 132],
    white_texture: miniquad::TextureId,
    loaded_pipelines: &'a [Pipeline; 2],

    scale: f32,
    view: Rectangle,
    cursor: Point,
    gfx_pipeline: GraphicPipeline,
    alpha: f32,

    anims: &'a mut HashMap<AnimId, GfxSeqAnim>,
    overlays: Vec<OverlayDefer>,
}

impl<'a> RenderContext<'a> {
    fn draw(&mut self) {
        if DEBUG_RENDER {
            let screen_size = miniquad::window::screen_size();
            d!("RenderContext::draw() [screen_size={screen_size:?}]");
        }
        self.draw_call(&self.draw_calls[&0], 0, DEBUG_RENDER);
        if DEBUG_RENDER {
            d!("RenderContext::draw() [DONE]");
        }
        // View should be reset now so draw overlays
        self.draw_overlays();
    }

    fn draw_overlays(&mut self) {
        let (screen_w, screen_h) = miniquad::window::screen_size();

        let overlays = std::mem::take(&mut self.overlays);
        for overlay in overlays {
            // screen_size() is physical; dividing by the overlay's
            // scale virtualizes it into the same unit space the defer
            // origin and Move offsets use (mirrors Window::draw's
            // screen_size/scale for the root view).
            self.view = Rectangle::new(0., 0., screen_w, screen_h);
            self.scale = overlay.scale;
            self.view.w /= self.scale;
            self.view.h /= self.scale;
            self.apply_view();

            self.cursor = overlay.pos;
            self.alpha = overlay.alpha;
            self.apply_model();

            for instr in overlay.instrs {
                match instr {
                    GfxDrawInstruction::Move(off) => {
                        self.cursor += off;
                        self.apply_model();
                    }
                    GfxDrawInstruction::Draw(mesh) => {
                        if DEBUG_RENDER {
                            d!("    draw_overlay({mesh:?})");
                        }
                        let images = match &mesh.textures {
                            Some(texs) => texs.iter().map(|(_, tex_id)| *tex_id).collect(),
                            None => vec![self.white_texture],
                        };
                        let bindings = Bindings {
                            vertex_buffers: vec![mesh.vertex_buffer],
                            index_buffer: mesh.index_buffer,
                            images,
                        };
                        self.ctx.apply_bindings(&bindings);
                        self.ctx.draw(0, mesh.num_elements, 1);
                    }
                    _ => unimplemented!(),
                }
            }
        }

        self.alpha = 1.;
    }

    fn apply_view(&mut self) {
        // Actual physical view
        let view = self.view * self.scale;
        let (_, screen_height) = window::screen_size();

        let view_x = view.x.round() as i32;
        let view_y = screen_height - (view.y + view.h);
        let view_y = view_y.round() as i32;
        let view_w = view.w.round() as i32;
        let view_h = view.h.round() as i32;

        // OpenGL does not like negative values here
        if view_w <= 0 || view_h <= 0 {
            return
        }

        if DEBUG_RENDER {
            d!("=> viewport {view_x} {view_y} {view_w} {view_h}");
        }
        self.ctx.apply_viewport(view_x, view_y, view_w, view_h);
        self.ctx.apply_scissor_rect(view_x, view_y, view_w, view_h);
    }

    fn apply_model(&mut self) {
        let off_x = self.cursor.x / self.view.w;
        let off_y = self.cursor.y / self.view.h;

        let scale_w = 1. / self.view.w;
        let scale_h = 1. / self.view.h;

        let model = glam::Mat4::from_translation(glam::Vec3::new(off_x, off_y, 0.)) *
            glam::Mat4::from_scale(glam::Vec3::new(scale_w, scale_h, 1.));

        let data: [u8; 64] = unsafe { std::mem::transmute_copy(&model) };
        self.uniforms_data[64..128].copy_from_slice(&data);
        self.uniforms_data[128..132].copy_from_slice(&self.alpha.to_ne_bytes());
        self.ctx.apply_uniforms_from_bytes(self.uniforms_data.as_ptr(), self.uniforms_data.len());
    }

    fn draw_call(&mut self, draw_call: &GfxDrawCall, mut indent: u32, mut is_debug: bool) {
        let ws = if is_debug { " ".repeat(indent as usize * 4) } else { String::new() };

        let old_scale = self.scale;
        let old_view = self.view;
        let old_cursor = self.cursor;
        let old_pipeline = self.gfx_pipeline;
        let old_alpha = self.alpha;

        for (idx, instr) in draw_call.instrs.iter().enumerate() {
            match instr {
                GfxDrawInstruction::SetScale(scale) => {
                    self.scale = *scale;
                    self.view.w /= self.scale;
                    self.view.h /= self.scale;
                    if is_debug {
                        d!("{ws}set_scale({scale})");
                    }
                }
                GfxDrawInstruction::SetAlpha(alpha) => {
                    self.alpha *= alpha;
                    self.uniforms_data[128..132].copy_from_slice(&self.alpha.to_ne_bytes());
                    self.ctx.apply_uniforms_from_bytes(
                        self.uniforms_data.as_ptr(),
                        self.uniforms_data.len(),
                    );
                    if is_debug {
                        d!("{ws}set_alpha({alpha})  alpha={}", self.alpha);
                    }
                }
                GfxDrawInstruction::Move(off) => {
                    self.cursor += *off;
                    if is_debug {
                        d!(
                            "{ws}move({off:?})  cursor={:?}, scale={}, view={:?}",
                            self.cursor,
                            self.scale,
                            self.view
                        );
                    }
                    self.apply_model();
                }
                GfxDrawInstruction::SetPos(pos) => {
                    self.cursor = old_cursor + *pos;
                    if is_debug {
                        d!(
                            "{ws}set_pos({pos:?})  cursor={:?}, scale={}, view={:?}",
                            self.cursor,
                            self.scale,
                            self.view
                        );
                    }
                    self.apply_model();
                }
                GfxDrawInstruction::ApplyView(view) => {
                    // Adjust view relative to cursor
                    self.view = *view + self.cursor + old_view.pos();

                    // We could just skip drawing when clipping rect isn't visible
                    // using an is_visible flag.
                    match self.view.clip(&old_view) {
                        Some(clipped) => self.view = clipped,
                        None => self.view = Rectangle::zero(),
                    }

                    // Cursor resets within the view
                    self.cursor = Point::zero();
                    if is_debug {
                        d!("{ws}apply_view({view:?})  scale={}, view={:?}", self.scale, self.view);
                    }
                    self.apply_view();
                    self.apply_model();
                }
                GfxDrawInstruction::Draw(mesh) => {
                    if is_debug {
                        d!("{ws}draw({mesh:?})");
                    }
                    let images = match &mesh.textures {
                        Some(texs) => texs.iter().map(|(_, tex_id)| *tex_id).collect(),
                        None => vec![self.white_texture],
                    };
                    let bindings = Bindings {
                        vertex_buffers: vec![mesh.vertex_buffer],
                        index_buffer: mesh.index_buffer,
                        images,
                    };
                    self.ctx.apply_bindings(&bindings);
                    self.ctx.draw(0, mesh.num_elements, 1);
                }
                GfxDrawInstruction::Animation(anim) => {
                    let Some(gfx_anim) = self.anims.get_mut(&anim.id) else {
                        panic!(
                            "Missing anim id={} epoch={} tag={:?} known_anims={:?}",
                            anim.id,
                            anim.epoch,
                            anim.tag,
                            self.anims.keys().collect::<Vec<_>>()
                        );
                    };
                    gfx_anim.is_visible = true;
                    if let Some(dc) = gfx_anim.tick() {
                        self.draw_call(&dc, indent + 1, is_debug);
                    }
                }
                GfxDrawInstruction::EnableDebug => {
                    if !is_debug {
                        indent = 0;
                    }
                    is_debug = true;
                    d!("Frame start");
                }
                GfxDrawInstruction::SetPipeline(pipeline) => {
                    self.gfx_pipeline = *pipeline;
                    let pipeline_idx = *pipeline as usize;
                    assert!(pipeline_idx < self.loaded_pipelines.len());
                    self.ctx.apply_pipeline(&self.loaded_pipelines[pipeline_idx]);
                    if is_debug {
                        d!("{ws}set_pipeline({pipeline:?})");
                    }
                }
                GfxDrawInstruction::Overlay(instrs) => {
                    // `self.view` is in virtual units and draw_overlays
                    // consumes this in virtual units (Move adds virtual
                    // offsets onto it), so the view origin passes
                    // through unscaled; dividing by the window scale
                    // here misplaces overlays on scaled displays.
                    let pos = self.view.pos() + self.cursor;
                    self.overlays.push(OverlayDefer {
                        scale: self.scale,
                        pos,
                        alpha: self.alpha,
                        instrs: instrs.clone(),
                    });
                }
            }
        }

        let mut draw_calls: Vec<_> =
            draw_call.dcs.iter().map(|key| (key, &self.draw_calls[key])).collect();
        draw_calls.sort_unstable_by_key(|(_, dc)| dc.z_index);

        for (dc_key, dc) in draw_calls {
            if is_debug {
                d!("{ws}drawcall {dc_key}");
            }
            self.draw_call(dc, indent + 1, is_debug);
        }

        self.scale = old_scale;

        if is_debug {
            d!("{ws}Frame close: cursor={old_cursor:?}, view={old_view:?}");
        }

        self.view = old_view;
        self.apply_view();

        self.cursor = old_cursor;
        self.gfx_pipeline = old_pipeline;
        self.alpha = old_alpha;
        let pipeline_idx = self.gfx_pipeline as usize;
        assert!(pipeline_idx < self.loaded_pipelines.len());
        self.ctx.apply_pipeline(&self.loaded_pipelines[pipeline_idx]);
        self.apply_model();
    }
}

type DcId = u64;

/// CRT post-processing parameters as set at app start. They are faded to
/// zero (brightness to 1.0) over CRT_FADE_SECS and the pass is then dropped.
#[derive(Clone, Copy, Debug)]
struct CrtParams {
    chromatic_aberration: f32,
    blur_amount: f32,
    blur_radius: f32,
    glow_intensity: f32,
    brightness: f32,
}

const CRT_START: CrtParams = CrtParams {
    chromatic_aberration: 0.008,
    blur_amount: 4.,
    blur_radius: 8.,
    glow_intensity: 10.,
    brightness: 4.08,
};

const CRT_FADE_SECS: f32 = 1.;

struct Stage {
    ctx: Box<dyn RenderingBackend>,
    #[cfg(target_os = "android")]
    libegl: egl::LibEgl,
    loaded_pipelines: [Pipeline; 2],
    white_texture: miniquad::TextureId,
    draw_calls: HashMap<DcId, GfxDrawCall>,

    /// CRT post-processing
    crt_pipeline: Pipeline,
    crt_pass: Option<RenderPass>,
    crt_texture: Option<miniquad::TextureId>,
    crt_vertex_buffer: Option<miniquad::BufferId>,
    crt_index_buffer: Option<miniquad::BufferId>,
    crt_size: (u32, u32),
    crt_start: Option<std::time::Instant>,

    textures: Box<HashMap<TextureId, miniquad::TextureId>>,
    buffers: Box<HashMap<BufferId, miniquad::BufferId>>,
    anims: Box<HashMap<AnimId, GfxSeqAnim>>,

    epoch: EpochIndex,
    method_recv: async_channel::Receiver<(EpochIndex, GraphicsMethod)>,
    event_pub: GraphicsEventPublisherPtr,
    renderer: Renderer,

    pruner: PruneMethodHeap,
    screen_state: ScreenState,

    /// Cached window node, looked up lazily on first touch event
    window_node: Option<SceneNodePtr>,
}

impl Stage {
    pub fn new() -> Self {
        let mut ctx: Box<dyn RenderingBackend> = window::new_rendering_backend();

        let god = GOD.get().unwrap();
        // Start a new epoch. This is a brand new UI run.
        let renderer = god.renderer.clone();
        let epoch = renderer.next_epoch();
        // This will start the app to start. Needed since we cannot get window size for init
        // until window is created.
        god.start_app(epoch);
        let method_recv = god.method_recv.clone();
        let event_pub = god.event_pub.clone();

        let white_texture = ctx.new_texture_from_rgba8(1, 1, &[255, 255, 255, 255]);

        let anims: HashMap<AnimId, GfxSeqAnim> = HashMap::new();

        let rgb_pipeline = shader::create_rgb_pipeline(&mut ctx);
        let yuv_pipeline = shader::create_yuv_pipeline(&mut ctx);
        let crt_pipeline = shader::create_crt_pipeline(&mut ctx);

        #[cfg(target_os = "android")]
        let libegl = egl::LibEgl::try_load().expect("Cant load LibEGL");

        let mut self_ = Stage {
            ctx,
            #[cfg(target_os = "android")]
            libegl,
            loaded_pipelines: [rgb_pipeline, yuv_pipeline],
            white_texture,
            crt_pipeline,
            crt_pass: None,
            crt_texture: None,
            crt_vertex_buffer: None,
            crt_index_buffer: None,
            crt_size: (0, 0),
            crt_start: None,
            draw_calls: HashMap::from([(
                0,
                GfxDrawCall { instrs: vec![], dcs: vec![], z_index: 0 },
            )]),

            textures: Box::new(HashMap::new()),
            buffers: Box::new(HashMap::new()),
            anims: Box::new(anims),

            epoch,
            method_recv,
            event_pub,
            renderer,

            pruner: PruneMethodHeap::new(epoch),
            screen_state: ScreenState::On,

            window_node: None,
        };
        self_.pruner.textures = &*self_.textures as *const _;
        self_.pruner.buffers = &*self_.buffers as *const _;
        self_.pruner.anims = &*self_.anims as *const _;
        self_
    }

    fn process_method(&mut self, mut method: GraphicsMethod) {
        //d!("Received method: {method:?}");
        match &mut method {
            GraphicsMethod::NewTexture((width, height, data, fmt, gtex_id, _)) => {
                self.method_new_texture(*width, *height, data, *fmt, *gtex_id)
            }
            GraphicsMethod::DeleteTexture((gtex_id, _)) => self.method_delete_texture(*gtex_id),
            GraphicsMethod::NewVertexBuffer((verts, gbuff_id, _)) => {
                self.method_new_vertex_buffer(verts, *gbuff_id)
            }
            GraphicsMethod::NewIndexBuffer((indices, gbuff_id, _)) => {
                self.method_new_index_buffer(indices, *gbuff_id)
            }
            GraphicsMethod::DeleteBuffer((gbuff_id, _, _)) => self.method_delete_buffer(*gbuff_id),
            GraphicsMethod::NewSeqAnim { id, frames_len, oneshot, tag: _ } => {
                self.method_new_anim(*id, *frames_len, *oneshot)
            }
            GraphicsMethod::UpdateSeqAnim { id, frame_idx, frame, tag: _ } => {
                self.method_update_anim(*id, *frame_idx, frame.clone())
            }
            GraphicsMethod::PauseSeqAnim { id, frame_idx, duration_ms, tag: _ } => {
                self.method_pause_anim(*id, *frame_idx, *duration_ms)
            }
            GraphicsMethod::DeleteSeqAnim((ganim_id, _)) => self.method_delete_anim(*ganim_id),
            GraphicsMethod::ReplaceGfxDrawCalls { ref mut dcs } => {
                let dcs = std::mem::take(dcs);
                self.method_replace_draw_calls(dcs);
            }
            GraphicsMethod::Noop => panic!("noop"),
        }
    }

    pub(self) fn method_new_texture(
        &mut self,
        width: u16,
        height: u16,
        data: &Vec<u8>,
        format: TextureFormat,
        gfx_texture_id: TextureId,
    ) {
        let fmt_size = format.size(width as u32, height as u32) as usize;
        assert_eq!(
            fmt_size,
            data.len(),
            "Texture data size mismatch for ID={gfx_texture_id}: \
             expected {fmt_size}, got {} for {width}x{height} {:?}",
            data.len(),
            format
        );
        let texture = self.ctx.new_texture_from_data_and_format(
            data,
            TextureParams {
                kind: TextureKind::Texture2D,
                format,
                width: width as _,
                height: height as _,
                wrap: TextureWrap::Clamp,
                min_filter: miniquad::FilterMode::Linear,
                mag_filter: miniquad::FilterMode::Linear,
                mipmap_filter: miniquad::MipmapFilterMode::None,
                allocate_mipmaps: false,
                sample_count: 1,
            },
        );
        if DEBUG_GFXAPI {
            d!("Invoked method: new_texture({width}, {height}, ..., {gfx_texture_id}) -> {texture:?}");
            //d!("Invoked method: new_texture({}, {}, ..., {}) -> {:?}\n{}",
            //       width, height, gfx_texture_id, texture,
            //       ansi_texture(width as usize, height as usize, &data));
        }
        if let Some(_) = self.textures.insert(gfx_texture_id, texture) {
            panic!("Duplicate texture ID={gfx_texture_id} detected!");
        }
    }
    pub(self) fn method_delete_texture(&mut self, gfx_texture_id: TextureId) {
        let Some(texture) = self.textures.remove(&gfx_texture_id) else {
            panic!("unknown texture {gfx_texture_id}")
        };
        if DEBUG_GFXAPI {
            d!("Invoked method: delete_texture({gfx_texture_id} => {texture:?})");
        }
        self.ctx.delete_texture(texture);
    }
    pub(self) fn method_new_vertex_buffer(&mut self, verts: &[Vertex], gfx_buffer_id: BufferId) {
        let buffer = self.ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(verts),
        );
        if DEBUG_GFXAPI {
            d!("Invoked method: new_vertex_buffer(..., {gfx_buffer_id}) -> {buffer:?}");
            //debug!(target: "gfx", "Invoked method: new_vertex_buffer({:?}, {}) -> {:?}",
            //       verts, gfx_buffer_id, buffer);
        }
        if let Some(_) = self.buffers.insert(gfx_buffer_id, buffer) {
            panic!("Duplicate vertex buffer ID={gfx_buffer_id} detected!")
        }
    }
    pub(self) fn method_new_index_buffer(&mut self, indices: &[u16], gfx_buffer_id: BufferId) {
        let buffer = self.ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );
        if DEBUG_GFXAPI {
            d!("Invoked method: new_index_buffer({gfx_buffer_id}) -> {buffer:?}");
            //debug!(target: "gfx", "Invoked method: new_index_buffer({:?}, {}) -> {:?}",
            //       indices, gfx_buffer_id, buffer);
        }
        if let Some(_) = self.buffers.insert(gfx_buffer_id, buffer) {
            panic!("Duplicate index buffer ID={gfx_buffer_id} detected!")
        }
    }
    pub(self) fn method_delete_buffer(&mut self, gfx_buffer_id: BufferId) {
        let Some(buffer) = self.buffers.remove(&gfx_buffer_id) else {
            panic!("unknown buffer {gfx_buffer_id}");
        };
        if DEBUG_GFXAPI {
            d!("Invoked method: delete_buffer({gfx_buffer_id} => {buffer:?})");
        }
        self.ctx.delete_buffer(buffer);
    }
    pub(self) fn method_new_anim(&mut self, gfx_anim_id: AnimId, frames_len: usize, oneshot: bool) {
        if DEBUG_GFXAPI {
            d!("Invoked method: new_anim({gfx_anim_id}, {frames_len}, {oneshot})");
        }
        if let Some(_) = self.anims.insert(gfx_anim_id, GfxSeqAnim::new(frames_len, oneshot)) {
            panic!("Duplicate anim ID={gfx_anim_id} detected!");
        }
    }
    pub(self) fn method_update_anim(
        &mut self,
        gfx_anim_id: AnimId,
        frame_idx: usize,
        frame: AnimFrame,
    ) {
        let Some(anim) = self.anims.get_mut(&gfx_anim_id) else {
            panic!("couldn't find anim {gfx_anim_id}");
        };
        if DEBUG_GFXAPI {
            d!("Invoked method: update_anim({gfx_anim_id}[{frame_idx}] => {frame:?})");
        }
        anim.set(frame_idx, frame, &self.textures, &self.buffers);
    }
    pub(self) fn method_delete_anim(&mut self, gfx_anim_id: AnimId) {
        let Some(anim) = self.anims.remove(&gfx_anim_id) else {
            panic!("couldn't find anim {gfx_anim_id}");
        };
        if DEBUG_GFXAPI {
            d!("Invoked method: delete_anim({} => {:?})", gfx_anim_id, anim);
        }
    }
    pub(self) fn method_pause_anim(
        &mut self,
        gfx_anim_id: AnimId,
        frame_idx: usize,
        duration_ms: u64,
    ) {
        let Some(anim) = self.anims.get_mut(&gfx_anim_id) else {
            panic!("couldn't find anim {gfx_anim_id}");
        };
        if DEBUG_GFXAPI {
            d!("Invoked method: pause_anim({gfx_anim_id}[{frame_idx}] for {duration_ms}ms)");
        }
        anim.hold(frame_idx, duration_ms);
    }
    fn method_replace_draw_calls(&mut self, dcs: Vec<(DcId, DrawCall)>) {
        if DEBUG_GFXAPI {
            d!("Invoked method: replace_draw_calls({:?})", dcs);
        }

        for (key, val) in dcs {
            let val = val.compile(&self.textures, &self.buffers);

            // Insert/replace draw call
            self.draw_calls.insert(key, val);
        }
    }

    fn egl_ctx_is_disabled(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            let egl_ctx = unsafe { (self.libegl.eglGetCurrentContext)() };
            egl_ctx.is_null()
        }
        #[cfg(not(target_os = "android"))]
        false
    }

    #[instrument(skip_all, target = "gfx::process")]
    fn process_methods(&mut self) {
        // Process as many methods as we can
        while let Ok((epoch, method)) = self.method_recv.try_recv() {
            if epoch < self.epoch {
                // Discard old rubbish
                t!(
                    "Discard method with old epoch: {epoch} curr: {} [method={}]",
                    self.epoch,
                    method.log_desc()
                );
                continue
            }
            assert_eq!(epoch, self.epoch);
            self.process_method(method);
        }
    }

    #[instrument(skip_all, target = "gfx::pruner")]
    fn prime_screen(&mut self) {
        let methods = self.pruner.recv_all();
        // Process all cached methods by the pruner from while the screen was off.
        for method in methods {
            // We discard draw calls here but process_method uses them so implement this
            // workaround.
            match method {
                GraphicsMethod::NewTexture(_) |
                GraphicsMethod::DeleteTexture(_) |
                GraphicsMethod::NewVertexBuffer(_) |
                GraphicsMethod::NewIndexBuffer(_) |
                GraphicsMethod::DeleteBuffer(_) |
                GraphicsMethod::NewSeqAnim { .. } |
                GraphicsMethod::UpdateSeqAnim { .. } |
                GraphicsMethod::PauseSeqAnim { .. } |
                GraphicsMethod::DeleteSeqAnim(_) => self.process_method(method),

                GraphicsMethod::ReplaceGfxDrawCalls { .. } => {
                    panic!("unsupported pruned methods should be dropped!")
                }

                GraphicsMethod::Noop => panic!("noop"),
            }
        }

        // Trigger a full screen redraw by sending a resize event
        let (width, height) = miniquad::window::screen_size();
        self.event_pub.notify_resize(Dimension::from([width, height]));

        #[cfg(target_os = "android")]
        {
            crate::android::request_apply_insets();
        }
    }

    /// Release the offscreen render target and quad of the CRT pass
    fn free_crt_resources(&mut self) {
        if let Some(pass) = self.crt_pass.take() {
            self.ctx.delete_render_pass(pass);
        }
        if let Some(texture) = self.crt_texture.take() {
            self.ctx.delete_texture(texture);
        }
        if let Some(buffer) = self.crt_vertex_buffer.take() {
            self.ctx.delete_buffer(buffer);
        }
        if let Some(buffer) = self.crt_index_buffer.take() {
            self.ctx.delete_buffer(buffer);
        }
        self.crt_size = (0, 0);
    }

    /// Current CRT parameters, interpolated from CRT_START towards zero with
    /// smoothstep easing. None once the fade has finished.
    fn crt_current_params(&mut self) -> Option<CrtParams> {
        let start = *self.crt_start.get_or_insert_with(std::time::Instant::now);
        let t = (start.elapsed().as_secs_f32() / CRT_FADE_SECS).clamp(0., 1.);
        if t >= 1. {
            return None
        }
        let s = 1. - t * t * (3. - 2. * t);
        Some(CrtParams {
            chromatic_aberration: CRT_START.chromatic_aberration * s,
            blur_amount: CRT_START.blur_amount * s,
            blur_radius: CRT_START.blur_radius * s,
            glow_intensity: CRT_START.glow_intensity * s,
            brightness: 1. + (CRT_START.brightness - 1.) * s,
        })
    }

    /// (Re)create the offscreen render target and fullscreen quad used by
    /// the CRT post-processing pass. Recreates on window resize.
    fn ensure_crt_pass(&mut self) {
        let (w, h) = window::screen_size();
        let w = (w.round() as u32).max(1);
        let h = (h.round() as u32).max(1);

        if self.crt_size == (w, h) && self.crt_pass.is_some() {
            return
        }

        self.free_crt_resources();

        let texture = self.ctx.new_render_texture(TextureParams {
            width: w,
            height: h,
            format: TextureFormat::RGBA8,
            wrap: TextureWrap::Clamp,
            min_filter: miniquad::FilterMode::Linear,
            mag_filter: miniquad::FilterMode::Linear,
            ..Default::default()
        });
        let pass = self.ctx.new_render_pass(texture, None);

        // Screen resolution is passed to the shader via vertex colors.
        // GL render targets store the first row at v=0 (bottom) so flip v,
        // Metal stores it at v=0 (top) so keep it as-is.
        let is_gl = self.ctx.info().backend == miniquad::Backend::OpenGl;
        let (v_top, v_bottom) = if is_gl { (1., 0.) } else { (0., 1.) };
        let verts = [
            Vertex { pos: [0., 0.], color: [w as f32, h as f32, 0., 1.], uv: [0., v_top] },
            Vertex { pos: [1., 0.], color: [w as f32, h as f32, 0., 1.], uv: [1., v_top] },
            Vertex { pos: [1., 1.], color: [w as f32, h as f32, 0., 1.], uv: [1., v_bottom] },
            Vertex { pos: [0., 1.], color: [w as f32, h as f32, 0., 1.], uv: [0., v_bottom] },
        ];
        let vertex_buffer = self.ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&verts),
        );

        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];
        let index_buffer = self.ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );

        self.crt_texture = Some(texture);
        self.crt_pass = Some(pass);
        self.crt_vertex_buffer = Some(vertex_buffer);
        self.crt_index_buffer = Some(index_buffer);
        self.crt_size = (w, h);
    }

    /// Blit the offscreen scene to the screen through the CRT shader
    fn draw_crt(&mut self, params: CrtParams) {
        self.ctx.begin_default_pass(PassAction::clear_color(0., 0., 0., 1.));
        self.ctx.apply_pipeline(&self.crt_pipeline);

        // Same top-left (0, 0) bottom-right (1, 1) projection, identity model
        let proj = glam::Mat4::from_translation(glam::Vec3::new(-1., 1., 0.)) *
            glam::Mat4::from_scale(glam::Vec3::new(2., -2., 1.));
        let model = glam::Mat4::IDENTITY;

        // Two mat4s followed by the five CRT parameter floats
        let mut uniforms_data = [0u8; 148];
        let data: [u8; 64] = unsafe { std::mem::transmute_copy(&proj) };
        uniforms_data[0..64].copy_from_slice(&data);
        let data: [u8; 64] = unsafe { std::mem::transmute_copy(&model) };
        uniforms_data[64..128].copy_from_slice(&data);
        uniforms_data[128..132].copy_from_slice(&params.chromatic_aberration.to_ne_bytes());
        uniforms_data[132..136].copy_from_slice(&params.blur_amount.to_ne_bytes());
        uniforms_data[136..140].copy_from_slice(&params.blur_radius.to_ne_bytes());
        uniforms_data[140..144].copy_from_slice(&params.glow_intensity.to_ne_bytes());
        uniforms_data[144..148].copy_from_slice(&params.brightness.to_ne_bytes());
        self.ctx.apply_uniforms_from_bytes(uniforms_data.as_ptr(), uniforms_data.len());

        let bindings = Bindings {
            vertex_buffers: vec![self.crt_vertex_buffer.unwrap()],
            index_buffer: self.crt_index_buffer.unwrap(),
            images: vec![self.crt_texture.unwrap()],
        };
        self.ctx.apply_bindings(&bindings);
        self.ctx.draw(0, 6, 1);
        self.ctx.end_render_pass();
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum ScreenState {
    // Screen is on as normal
    On,
    // First update since screen has gone off
    SwitchOff,
    // Subsequent updates after SwitchOff state
    Off,
    // First update when screen is on but before draw has been called
    ReadyOn,
    // First update and draw has been called
    PrimedOn,
    // Second update ready to process pruned buffered allocs
    SwitchOn,
}

impl ScreenState {
    fn update(&mut self, egl_is_disabled: bool) {
        use ScreenState::*;
        *self = if egl_is_disabled {
            match self {
                On | ReadyOn | PrimedOn | SwitchOn => SwitchOff,
                SwitchOff => Off,
                Off => Off,
            }
        } else {
            match self {
                SwitchOff | Off => ReadyOn,
                ReadyOn => PrimedOn,
                PrimedOn => SwitchOn,
                SwitchOn => On,
                On => On,
            }
        };
    }
}

impl EventHandler for Stage {
    fn update(&mut self) {
        // todo: trax is all messed up in this func

        let old_screen_state = self.screen_state;
        self.screen_state.update(self.egl_ctx_is_disabled());
        if self.screen_state != old_screen_state {
            d!("Switching screen state {old_screen_state:?} => {:?}", self.screen_state);

            match self.screen_state {
                ScreenState::SwitchOff => {
                    self.event_pub.notify_screen_changed(false);
                }
                ScreenState::ReadyOn => {
                    self.event_pub.notify_screen_changed(true);
                }
                _ => {}
            }
        }

        match self.screen_state {
            ScreenState::SwitchOff => {
                // Screen is off so collect all methods into the pruner
                self.pruner.drain(&self.method_recv);
            }
            ScreenState::Off => {
                // Screen is off so collect all methods into the pruner
                self.pruner.drain(&self.method_recv);
            }
            ScreenState::ReadyOn => {
                // We actually want to skip draining the prune queue the first time so
                // miniquad draw() actually gets a chance to be called first.
                // Otherwise we will see a black screen for a sec or so while update() is running.
            }
            ScreenState::PrimedOn => {
                self.prime_screen();
            }
            ScreenState::SwitchOn => {
                // This should have been cleared in previous PrimedOn state
                let methods = self.pruner.recv_all();
                assert!(methods.is_empty());

                self.process_methods();
            }
            ScreenState::On => {
                self.process_methods();
            }
        }
    }

    fn draw(&mut self) {
        let crt_params = self.crt_current_params();

        // Keep the offscreen pass alive only while the effect is fading in
        // strength; drop it once the parameters have reached zero
        if crt_params.is_some() {
            self.ensure_crt_pass();
        } else if self.crt_pass.is_some() {
            self.free_crt_resources();
        }
        let crt_pass = self.crt_pass;

        // Render the scene into the offscreen CRT render target when available,
        // otherwise straight to the default framebuffer
        if let Some(pass) = crt_pass {
            self.ctx.begin_pass(Some(pass), PassAction::clear_color(0., 0., 0., 1.));
        } else {
            self.ctx.begin_default_pass(PassAction::clear_color(0., 0., 0., 1.));
        }

        // Apply default RGB pipeline
        self.ctx.apply_pipeline(&self.loaded_pipelines[GraphicPipeline::RGB as usize]);

        // This will make the top left (0, 0) and the bottom right (1, 1)
        // Default is (-1, 1) -> (1, -1)
        let proj = glam::Mat4::from_translation(glam::Vec3::new(-1., 1., 0.)) *
            glam::Mat4::from_scale(glam::Vec3::new(2., -2., 1.));

        let mut uniforms_data = [0u8; 132];
        let data: [u8; 64] = unsafe { std::mem::transmute_copy(&proj) };
        uniforms_data[0..64].copy_from_slice(&data);
        uniforms_data[128..132].copy_from_slice(&1.0f32.to_ne_bytes());
        //let data: [u8; 64] = unsafe { std::mem::transmute_copy(&model) };
        //uniforms_data[64..].copy_from_slice(&data);
        assert_eq!(132, 2 * UniformType::Mat4.size() + UniformType::Float1.size());

        let (screen_w, screen_h) = miniquad::window::screen_size();

        // Mark all anims as invisible
        for (_, anim) in self.anims.iter_mut() {
            anim.is_visible = false;
        }

        let mut render_ctx = RenderContext {
            ctx: &mut self.ctx,
            draw_calls: &self.draw_calls,
            uniforms_data,
            white_texture: self.white_texture,
            loaded_pipelines: &self.loaded_pipelines,
            scale: 1.,
            view: Rectangle::from([0., 0., screen_w, screen_h]),
            cursor: Point::zero(),
            gfx_pipeline: GraphicPipeline::RGB,
            alpha: 1.,
            anims: &mut self.anims,
            overlays: vec![],
        };
        render_ctx.draw();

        self.ctx.end_render_pass();

        // Post-process the offscreen scene through the CRT shader
        if let (Some(_), Some(params)) = (crt_pass, crt_params) {
            self.draw_crt(params);
        }

        self.ctx.commit_frame();
    }

    fn resize_event(&mut self, width: f32, height: f32) {
        t!("resize_event({width}, {height})");
        let filename = get_window_size_filename();
        if let Some(parent) = filename.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = File::create(filename) {
            (width as i32).encode(&mut file).unwrap();
            (height as i32).encode(&mut file).unwrap();
        }

        self.event_pub.notify_resize(Dimension::from([width, height]));
    }

    fn key_down_event(&mut self, keycode: KeyCode, mods: KeyMods, repeat: bool) {
        self.event_pub.notify_key_down(keycode, mods, repeat);
    }
    fn key_up_event(&mut self, keycode: KeyCode, mods: KeyMods) {
        self.event_pub.notify_key_up(keycode, mods);
    }
    fn char_event(&mut self, chr: char, mods: KeyMods, repeat: bool) {
        self.event_pub.notify_char(chr, mods, repeat);
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        let pos = Point::from([x, y]);
        self.event_pub.notify_mouse_btn_down(button, pos);
    }
    fn mouse_button_up_event(&mut self, button: MouseButton, x: f32, y: f32) {
        let pos = Point::from([x, y]);
        self.event_pub.notify_mouse_btn_up(button, pos);
    }
    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        let pos = Point::from([x, y]);
        self.event_pub.notify_mouse_move(pos);
    }
    fn mouse_wheel_event(&mut self, x: f32, y: f32) {
        let pos = Point::from([x, y]);
        self.event_pub.notify_mouse_wheel(pos);
    }

    /// The id corresponds to multi-touch. Multiple touch events have different ids.
    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        let pos = Point::from([x, y]);

        // Lazy cache window on first touch event
        if self.window_node.is_none() {
            let god = GOD.get().unwrap();
            self.window_node = god.app.sg_root.lookup_node("/window");
        }

        if let Some(window_node) = &self.window_node {
            match window_node.pimpl() {
                Pimpl::Window(win) => {
                    // All touch interaction flows through the gesture
                    // session, fed here at the Stage entry.
                    win.feed_gesture(phase, id, pos);
                }
                _ => panic!(),
            }
        }
    }

    fn quit_requested_event(&mut self) {
        debug!(target: "gfx", "quit requested");
        let god = GOD.get().unwrap();
        god.stop_app();
    }

    fn window_minimized_event(&mut self) {
        debug!(target: "gfx", "window minimized");
        #[cfg(target_os = "android")]
        {
            miniquad::window::set_sleep_interval(None);

            // Drive the screen-off transition here instead of waiting for the
            // next update() tick: with the event loop paused there may be no
            // ticks until the screen comes back on.
            self.screen_state = ScreenState::SwitchOff;
            self.event_pub.notify_screen_changed(false);
            self.pruner.drain(&self.method_recv);
        }
    }

    fn window_restored_event(&mut self) {
        debug!(target: "gfx", "window restored");
        #[cfg(target_os = "android")]
        miniquad::window::set_sleep_interval(Some(SLEEP_INTERVAL_MS));
    }
}

/// Android: periodic wakeup interval for the blocking event loop.
/// Used in the `Conf` and restored in `window_restored_event`.
const SLEEP_INTERVAL_MS: u32 = 40;

// TODO: Not urgent, maybe displace it directly into miniquad later
/// The multisample counts the device's window configs support.
pub fn probe_sample_counts() -> Vec<i32> {
    static COUNTS: OnceLock<Vec<i32>> = OnceLock::new();
    COUNTS.get_or_init(|| unsafe { probe_impl() }).clone()
}

#[cfg(target_os = "android")]
unsafe fn probe_impl() -> Vec<i32> {
    let libegl = LibEgl::try_load().unwrap();
    let display = (libegl.eglGetDisplay)(null_mut());
    // No display.
    if (libegl.eglInitialize)(display, null_mut(), null_mut()) == 0 {
        return vec![1];
    }

    let mut cfgs: [EGLConfig; 64] = [null_mut(); 64];
    let mut n: EGLint = 0;
    (libegl.eglGetConfigs)(display, cfgs.as_mut_ptr() as _, 64, &mut n);

    let attrib = |config, name: u32, val: &mut i32| {
        (libegl.eglGetConfigAttrib)(display, config, name as _, val) == 1
    };

    let mut found: Vec<i32> = vec![1];
    for &config in &cfgs[..n as usize] {
        let (mut r, mut g, mut b, mut d, mut st, mut s) = (0, 0, 0, 0, 0, 0);
        // Imitates miniquad's own window config request
        // (src/native/egl.rs, create_egl_context:189-194).
        if attrib(config, EGL_RED_SIZE, &mut r) &&
            attrib(config, EGL_GREEN_SIZE, &mut g) &&
            attrib(config, EGL_BLUE_SIZE, &mut b) &&
            attrib(config, EGL_DEPTH_SIZE, &mut d) &&
            attrib(config, EGL_SURFACE_TYPE, &mut st) &&
            attrib(config, EGL_SAMPLES, &mut s) &&
            st & EGL_WINDOW_BIT as i32 != 0 &&
            (r, g, b) == (8, 8, 8) &&
            d >= 16 &&
            s > 1
        {
            found.push(s);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

#[cfg(not(target_os = "android"))]
unsafe fn probe_impl() -> Vec<i32> {
    vec![1, 2, 4, 8, 16]
}

pub fn run_gui(linux_backend: miniquad::conf::LinuxBackend) {
    let mut window_width = 1024;
    let mut window_height = 768;
    if let Ok(mut file) = File::open(get_window_size_filename()) {
        window_width = Decodable::decode(&mut file).unwrap();
        window_height = Decodable::decode(&mut file).unwrap();
    }
    debug!(target: "gfx", "Window size {window_width} x {window_height}");

    let sample_counts = probe_sample_counts();
    let god = GOD.get().unwrap();
    let persisted = smol::block_on(god.app_db.setting_get("win.sample_count", 0))
        .ok()
        .flatten()
        .and_then(|data| String::decode(&mut Cursor::new(&data)).ok())
        .and_then(|val| val.parse::<i32>().ok())
        .filter(|n| sample_counts.contains(n));
    let sample_count = persisted.unwrap_or_else(|| (*sample_counts.last().unwrap()).min(8));
    debug!(target: "gfx", "MSAA sample count {sample_count}");

    let mut conf = miniquad::conf::Conf {
        window_title: "DarkFi".to_string(),
        window_width,
        window_height,
        high_dpi: true,
        window_resizable: true,
        sample_count,
        platform: miniquad::conf::Platform {
            linux_backend,
            #[cfg(target_os = "android")]
            blocking_event_loop: true,
            sleep_interval_ms: Some(SLEEP_INTERVAL_MS),
            android_panic_hook: false,
            ..Default::default()
        },
        icon: Some(miniquad::conf::Icon {
            small: favico::SMALL,
            medium: favico::MEDIUM,
            big: favico::BIG,
        }),
        ..Default::default()
    };
    let metal = std::env::args().nth(1).as_deref() == Some("metal");
    conf.platform.apple_gfx_api =
        if metal { conf::AppleGfxApi::Metal } else { conf::AppleGfxApi::OpenGl };

    miniquad::start(conf, || Box::new(Stage::new()));
}
