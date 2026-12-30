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
    gfx::{DebugTag, DrawInstruction, Point, Rectangle, Renderer},
    mesh::Color,
    prop::{PropertyAtomicGuard, PropertyColor, PropertyFloat32, PropertyStr},
    text::{self, FONT_STACK},
};

use super::driver::ParleyDriverWrapper;

pub struct Editor {
    editor: parley::PlainEditor<Color>,

    text: PropertyStr,
    font_size: PropertyFloat32,
    text_color: PropertyColor,
    window_scale: PropertyFloat32,
    lineheight: PropertyFloat32,
}

impl Editor {
    pub fn new(
        text: PropertyStr,
        font_size: PropertyFloat32,
        text_color: PropertyColor,
        window_scale: PropertyFloat32,
        lineheight: PropertyFloat32,
    ) -> Self {
        let editor = parley::PlainEditor::new(1.);
        //let atxt = "A berry is a small, pulpy, and often edible fruit. Typically, berries are juicy, rounded, brightly colored, sweet, sour or tart, and do not have a stone or pit, although many pips or seeds may be present. Common examples of berries in the culinary sense are strawberries, raspberries, blueberries, blackberries, white currants, blackcurrants, and redcurrants. In Britain, soft fruit is a horticultural term for such fruits. The common usage of the term berry is different from the scientific or botanical definition of a berry, which refers to a fruit produced from the ovary of a single flower where the outer layer of the ovary wall develops into an edible fleshy portion (pericarp). The botanical definition includes many fruits that are not commonly known or referred to as berries, such as grapes, tomatoes, cucumbers, eggplants, bananas, and chili peppers.";
        //editor.set_text(atxt);
        Self { text, editor, font_size, text_color, window_scale, lineheight }
    }

    // These are android specific
    #[allow(dead_code)]
    pub fn init(&mut self) {}
    #[allow(dead_code)]
    pub fn setup(&mut self) {}
    pub fn focus(&self) {}
    pub fn unfocus(&self) {}

    pub fn on_text_prop_changed(&mut self) {
        // Get modified text property
        let txt = self.text.get();
        // Update Parley text buffer
        self.editor.set_text(&txt);
        // Refresh our layout
        self.refresh();
        self.set_selection(txt.len(), txt.len());
    }
    pub fn on_buffer_changed(&mut self, atom: &mut PropertyAtomicGuard) {
        self.text.set(atom, self.editor.raw_text());
    }

    pub fn refresh(&mut self) {
        let font_size = self.font_size.get();
        let text_color = self.text_color.get();
        let window_scale = self.window_scale.get();
        let lineheight = self.lineheight.get();

        self.editor.set_scale(window_scale);
        let mut styles = parley::StyleSet::new(font_size);
        styles.insert(parley::StyleProperty::LineHeight(parley::LineHeight::FontSizeRelative(
            lineheight,
        )));
        styles.insert(parley::StyleProperty::from(FONT_STACK));
        styles.insert(parley::StyleProperty::Brush(text_color));
        styles.insert(parley::StyleProperty::OverflowWrap(parley::OverflowWrap::Anywhere));
        *self.editor.edit_styles() = styles;

        let mut font_ctx = text::GLOBAL_FONT_CTX.clone();
        text::THREAD_LAYOUT_CTX.with(|layout_ctx| {
            let mut layout_ctx = layout_ctx.borrow_mut();
            self.editor.refresh_layout(&mut font_ctx, &mut layout_ctx);
        });
    }

    pub fn layout(&self) -> &parley::Layout<Color> {
        self.editor.try_layout().unwrap()
    }

    /// Render the editor text. Meshes are emitted in virtual units.
    pub fn render_instrs(&self, renderer: &Renderer, tag: DebugTag) -> Vec<DrawInstruction> {
        text::render_raw_layout(self.layout(), self.window_scale.get(), renderer, tag)
    }

    /// Selection highlight rectangles in virtual units.
    pub fn selection_rects(&self) -> Vec<Rectangle> {
        let mut rects = vec![];
        let sel = self.selection(1);
        if sel.is_collapsed() {
            return rects
        }

        let scale = self.window_scale.get();
        let layout = self.layout();
        sel.geometry_with(layout, |rect: parley::BoundingBox, _| {
            rects.push(Rectangle::from(rect) / scale);
        });
        rects
    }

    /// Selection anchor and focus endpoint positions in virtual units.
    pub fn selection_endpoints(&self) -> Option<(Point, Point)> {
        let sel = self.selection(1);
        if sel.is_collapsed() {
            return None
        }

        let scale = self.window_scale.get();
        let layout = self.layout();
        let first = Rectangle::from(sel.anchor().geometry(layout, 0.)).pos() / scale;
        let last = Rectangle::from(sel.focus().geometry(layout, 0.)).pos() / scale;
        Some((first, last))
    }

    pub fn move_to_pos(&mut self, _: Point) {
        unimplemented!()
    }

    /// Select the word under `pos`. Returns whether a word was selected.
    pub fn select_word_at_point(&mut self, _: Point) -> bool {
        unimplemented!()
    }

    pub fn get_cursor_pos(&self) -> Point {
        let scale = self.window_scale.get();
        let cursor_rect = self.editor.cursor_geometry(0.).unwrap();
        let cursor_pos = Point::new(cursor_rect.x0 as f32 / scale, cursor_rect.y0 as f32 / scale);
        cursor_pos
    }

    pub fn insert(&mut self, txt: &str, atom: &mut PropertyAtomicGuard) {
        self.driver().insert_or_replace_selection(&txt);
        self.on_buffer_changed(atom);
    }

    pub fn driver(&mut self) -> ParleyDriverWrapper<'_> {
        ParleyDriverWrapper::new(&mut self.editor)
    }

    pub fn set_width(&mut self, w: f32) {
        // The editor layout is physical so scale the virtual width up.
        self.editor.set_width(Some(w * self.window_scale.get()));
    }
    pub fn width(&self) -> f32 {
        self.layout().full_width() / self.window_scale.get()
    }
    pub fn height(&self) -> f32 {
        self.layout().height() / self.window_scale.get()
    }

    pub fn selected_text(&self) -> Option<String> {
        self.editor.selected_text().map(str::to_string)
    }
    pub fn selection(&self, side: isize) -> parley::Selection {
        assert!(side == 1);
        *self.editor.raw_selection()
    }
    /// Android uses byte indexes whereas parley has its own things. So this API is a compromise
    /// between them both.
    pub fn set_selection(&mut self, select_start: usize, select_end: usize) {
        self.driver().select_byte_range(select_start, select_end);
    }

    pub fn select_all(&mut self) {
        self.driver().select_all();
    }

    #[allow(dead_code)]
    pub fn buffer(&self) -> String {
        self.editor.raw_text().to_string()
    }
}
