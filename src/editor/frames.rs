//! The frames of an animated drawing: which one is being edited, and their order.

use gpui::{Context, Div, Window, div, prelude::*, px, rgb};

use super::{
    Editor,
    draw::wide_button,
    fields::Field,
    history::Kind,
    theme,
    widgets::{Label, caption, control, hint, icon},
};
use crate::{
    config::{Crosshair, MAX_FRAMES},
    drawing::Drawing,
};

/// A frame picked up in the row of frames.
struct DraggedFrame(usize);

impl Editor {
    /// The frame that shows and that the tools draw on, counted from 0. Undo may have taken
    /// away the one that was chosen.
    pub(super) fn frame(&self) -> usize {
        let count = self.config.active_crosshair().frame_count();
        self.frame.min(count - 1)
    }

    pub(super) fn drawing(&self) -> &Drawing {
        self.config.active_crosshair().frame(self.frame())
    }

    /// The active preset with the frame that is being edited.
    pub(super) fn shown_crosshair(&self) -> Crosshair {
        self.config.active_crosshair().at_frame(self.frame())
    }

    pub(super) fn go_to_frame(&mut self, index: usize, cx: &mut Context<Self>) {
        self.history.seal();
        self.frame = index;
        cx.notify();
    }

    /// To the next frame, or with -1 to the one before. After the last comes the first.
    pub(super) fn step_frame(&mut self, step: isize, cx: &mut Context<Self>) {
        let count = self.config.active_crosshair().frame_count() as isize;
        let index = (self.frame() as isize + step).rem_euclid(count);
        self.go_to_frame(index as usize, cx);
    }

    /// Changes the list of frames and goes to the one that `change` returns.
    fn edit_frames(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Vec<Drawing>) -> usize,
    ) {
        let mut frames = self.config.active_crosshair().frames();
        let index = change(&mut frames);
        self.edit(Kind::Step, cx, |crosshair| crosshair.set_frames(frames));
        self.frame = index;
    }

    /// Adds a copy of the frame after it, as most of the picture often stays.
    pub(super) fn add_frame(&mut self, cx: &mut Context<Self>) {
        let index = self.frame();
        if self.config.active_crosshair().frame_count() >= MAX_FRAMES {
            self.say(format!("A drawing can have {MAX_FRAMES} frames."), cx);
            return;
        }
        self.edit_frames(cx, |frames| {
            frames.insert(index + 1, frames[index].clone());
            index + 1
        });
    }

    pub(super) fn delete_frame(&mut self, cx: &mut Context<Self>) {
        let index = self.frame();
        self.edit_frames(cx, |frames| {
            if frames.len() > 1 {
                frames.remove(index);
            }
            index.saturating_sub(1)
        });
        self.say_undoable(format!("Deleted frame {}.", index + 1), cx);
    }

    fn move_frame(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        self.edit_frames(cx, |frames| {
            if from < frames.len() && to < frames.len() {
                let frame = frames.remove(from);
                frames.insert(to, frame);
            }
            to
        });
    }

    /// The row of frames and what can be done with them, in the drawing's properties.
    pub(super) fn animation(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let current = self.frame();
        let count = self.config.active_crosshair().frame_count();
        let frames = (0..count).map(|index| {
            let chosen = index == current;
            cell(("frame", index))
                .text_color(rgb(if chosen { theme::DEEP } else { theme::TEXT }))
                .bg(rgb(if chosen { theme::ACCENT } else { theme::RAISED }))
                .when(!chosen, |cell| {
                    cell.hover(|style| style.bg(rgb(theme::HOVER)))
                })
                .child((index + 1).to_string())
                .drag_over::<DraggedFrame>(|style, _, _, _| style.border_color(rgb(theme::MARK)))
                .on_click(cx.listener(move |this, _, _, cx| this.go_to_frame(index, cx)))
                .on_drag(DraggedFrame(index), move |_, _, _, cx| {
                    cx.new(|_| Label(format!("Frame {}", index + 1).into()))
                })
                .on_drop(cx.listener(move |this, dragged: &DraggedFrame, _, cx| {
                    this.move_frame(dragged.0, index, cx);
                }))
        });
        let frames: Vec<_> = frames.collect();
        let add = cell(("add-frame", 0))
            .bg(rgb(theme::WELL))
            .hover(|style| style.bg(rgb(theme::RAISED)))
            .when(count >= MAX_FRAMES, |cell| cell.opacity(0.4))
            .font_family(theme::ICONS)
            .text_size(px(11.))
            .child(icon::ADD)
            .tooltip(hint("Add a copy of this frame"))
            .on_click(cx.listener(|this, _, _, cx| this.add_frame(cx)));
        let row = div()
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .children(frames)
            .child(add);
        let animated = count > 1;
        let about = if animated {
            "It plays on your screen. The keys , and . go through the frames. Drag one to move it."
        } else {
            "Add a frame and change it, and the drawing moves on your screen."
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(row)
            .children(animated.then(|| self.number(Field::FrameSpeed, window, cx)))
            .child(caption(about))
            .children(animated.then(|| {
                wide_button("delete-frame", "Delete frame")
                    .on_click(cx.listener(|this, _, _, cx| this.delete_frame(cx)))
            }))
    }
}

fn cell(id: (&'static str, usize)) -> gpui::Stateful<Div> {
    control(id)
        .justify_center()
        .size(px(28.))
        .rounded(px(5.))
        .text_size(px(12.))
}
