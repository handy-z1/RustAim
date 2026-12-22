//! Pictures as crosshairs: chosen from a dialog, dropped on the window or pasted.

use std::path::PathBuf;

use anyhow::Result;
use gpui::{
    AnyElement, ClipboardEntry, ClipboardItem, Context, PathPromptOptions, Window, div, prelude::*,
    px,
};

use super::{
    Editor, Page,
    draw::wide_button,
    fields::Field,
    history::Kind,
    layers::Layer,
    widgets::{caption, hint, row_switch},
};
use crate::{images, templates};

/// The size of a new picture, unless it is small enough to show as it is.
const USUAL_SIZE: i32 = 64;

impl Editor {
    /// Lets the user choose a picture: for a new preset, or for the current one.
    pub(super) fn choose_picture(
        &mut self,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Use picture".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let chosen = chosen.await;
            let _ = this.update_in(cx, |this, window, cx| match chosen {
                Ok(Ok(Some(paths))) => this.add_picture_file(paths, new, window, cx),
                Ok(Err(error)) => this.say(format!("Can't open the file dialog: {error}"), cx),
                _ => {}
            });
        })
        .detach();
    }

    /// Uses the first of `paths`.
    pub(super) fn add_picture_file(
        &mut self,
        paths: impl IntoIterator<Item = PathBuf>,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = paths.into_iter().next() {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let name: String = name.chars().take(24).collect();
            self.use_picture(images::add_file(&path), &name, new, window, cx);
        }
    }

    /// Uses a picture from the clipboard. Returns whether there was one.
    pub(super) fn paste_picture(
        &mut self,
        item: &ClipboardItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let new = self.page != Page::Design;
        for entry in item.entries() {
            match entry {
                ClipboardEntry::Image(image) => {
                    let added = images::add(&image.bytes, "pasted");
                    self.use_picture(added, "Picture", new, window, cx);
                    return true;
                }
                ClipboardEntry::ExternalPaths(paths) => {
                    self.add_picture_file(paths.paths().to_vec(), new, window, cx);
                    return true;
                }
                ClipboardEntry::String(_) => {}
            }
        }
        false
    }

    fn use_picture(
        &mut self,
        added: Result<String>,
        name: &str,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let file = match added {
            Ok(file) => file,
            Err(error) => {
                self.say(format!("Picture not added: {error}."), cx);
                return;
            }
        };
        let natural = images::load(&file, false).map_or(0, |it| it.width.max(it.height));
        let size = if (1..=96).contains(&natural) {
            natural
        } else {
            USUAL_SIZE
        };
        if new {
            let mut crosshair = templates::blank(name);
            crosshair.image.enabled = true;
            crosshair.image.file = file;
            crosshair.image.size = size;
            if !self.add_preset(crosshair, window, cx) {
                return;
            }
        } else {
            self.edit(Kind::Step, cx, |crosshair| {
                let image = &mut crosshair.image;
                // A replaced picture keeps its place.
                if image.file.is_empty() {
                    image.size = size;
                }
                image.enabled = true;
                image.file = file;
            });
        }
        self.select_layer(Layer::Image, window, cx);
        let picture = images::shown_by(&self.config.active_crosshair().image);
        let said = if picture.is_some_and(|picture| picture.moves()) {
            "Added the picture. It plays on your screen. Pull its corner to change the size."
        } else {
            "Added the picture. Pull its corner to change the size."
        };
        self.say_undoable(said, cx);
    }

    /// The image layer's properties.
    pub(super) fn picture_settings(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let image = &self.config.active_crosshair().image;
        let chosen = !image.file.is_empty();
        let label = if chosen {
            "Choose another picture"
        } else {
            "Choose a picture"
        };
        let choose = wide_button("choose", label)
            .w_full()
            .on_click(cx.listener(|this, _, window, cx| this.choose_picture(false, window, cx)));
        let about = "PNG, JPG, GIF, WebP or BMP. You can also drop one here or paste it.";
        let mut rows = vec![choose.into_any_element()];
        if !chosen {
            rows.push(caption(about).pt(px(8.)).into_any_element());
            return rows;
        }
        if images::load(&image.file, image.remove_background).is_none() {
            let missing = format!("{} is missing. Choose it again.", image.file);
            rows.push(caption(missing).pt(px(8.)).into_any_element());
        }
        let background = row_switch(
            "background",
            "Remove background",
            image.remove_background,
            cx.listener(|this, _, _, cx| {
                this.edit(Kind::Step, cx, |crosshair| {
                    crosshair.image.remove_background ^= true;
                });
            }),
        );
        let recolor = row_switch(
            "recolor",
            "Use the crosshair color",
            image.recolor,
            cx.listener(|this, _, window, cx| {
                this.edit(Kind::Step, cx, |crosshair| crosshair.image.recolor ^= true);
                this.sync_inputs(window, cx);
            }),
        );
        let convert = wide_button("convert", "Convert to drawing")
            .w_full()
            .tooltip(hint(
                "Replaces the layers with one drawing you can edit pixel by pixel. Undo brings them back.",
            ))
            .on_click(cx.listener(|this, _, window, cx| this.turn_into_pixels(window, cx)));
        rows.extend([
            div()
                .pt(px(4.))
                .child(self.number(Field::ImageSize, window, cx))
                .into_any_element(),
            self.number(Field::ImageRotation, window, cx)
                .into_any_element(),
            background.into_any_element(),
            recolor.into_any_element(),
            div().pt(px(6.)).child(convert).into_any_element(),
        ]);
        rows
    }
}
