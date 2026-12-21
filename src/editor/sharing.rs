//! Getting a crosshair out of the editor: as a code to paste, or as a picture.

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, bail};
use gpui::{ClipboardItem, Context, Div, Window, div, prelude::*, px};
use image::{ImageFormat, Rgba, RgbaImage};

use rustaim_gamecodes::Game;

use super::{Editor, draw::wide_button, preview, widgets::hint};
use crate::{config::Crosshair, export, raster::Bitmap, share, win32};

impl Editor {
    pub(super) fn sharing(&self, cx: &mut Context<Self>) -> Div {
        let code = wide_button("copy-code", "Copy code")
            .flex_1()
            .tooltip(hint("A text that gives others this crosshair (Ctrl+C)"))
            .on_click(cx.listener(|this, _, _, cx| this.copy_code(cx)));
        let picture = wide_button("save-picture", "Save as PNG")
            .flex_1()
            .tooltip(hint(
                "A transparent picture with the aim point in the middle",
            ))
            .on_click(cx.listener(|this, _, window, cx| this.save_picture(window, cx)));
        let game = |id, label, game: Game, about| {
            wide_button(id, label)
                .flex_1()
                .tooltip(hint(about))
                .on_click(cx.listener(move |this, _, _, cx| this.copy_game_code(game, cx)))
        };
        let valorant = game(
            "copy-valorant",
            "Copy for Valorant",
            Game::Valorant,
            "A code to import in Valorant's crosshair settings",
        );
        let cs2 = game(
            "copy-cs2",
            "Copy for CS2",
            Game::Cs2,
            "A code to import in CS2's crosshair settings, sized for your monitor",
        );
        let row = || div().flex().gap(px(6.));
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(row().child(code).child(picture))
            .child(row().child(valorant).child(cs2))
    }

    /// Puts a code that `game` imports on the clipboard, and says what the game can't show.
    pub(super) fn copy_game_code(&mut self, game: Game, cx: &mut Context<Self>) {
        let height = win32::screen(self.config.monitor).map_or(1080, |screen| screen.height());
        let exported = export::export(self.config.active_crosshair(), game, height);
        let name = match game {
            Game::Valorant => "Valorant",
            Game::Cs2 => "CS2",
        };
        cx.write_to_clipboard(ClipboardItem::new_string(exported.code));
        let said = match exported.left_out.as_slice() {
            [] => format!("Copied. Paste it in {name}'s crosshair settings with Import."),
            [one] => format!("Copied without {one}, which {name} can't show."),
            [many @ .., last] => format!(
                "Copied without {} and {last}, which {name} can't show.",
                many.join(", ")
            ),
        };
        self.say(said, cx);
    }

    /// Puts the code of the active preset on the clipboard.
    pub(super) fn copy_code(&mut self, cx: &mut Context<Self>) {
        let crosshair = self.config.active_crosshair();
        let code = match share::encode(crosshair) {
            Ok(code) => code,
            Err(error) => {
                self.say(format!("Not copied: {error}."), cx);
                return;
            }
        };
        let said = if crosshair.image.enabled && !crosshair.image.file.is_empty() {
            "Copied without the picture. Convert it to a drawing first to share it, too."
        } else {
            "Copied. Others can paste it into RustAim with Ctrl+V."
        };
        cx.write_to_clipboard(ClipboardItem::new_string(code));
        self.say(said, cx);
    }

    /// Asks where to save the active preset as a picture.
    fn save_picture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let crosshair = self.config.active_crosshair().clone();
        let folder = directories::UserDirs::new()
            .and_then(|dirs| dirs.picture_dir().map(Path::to_path_buf))
            .unwrap_or_default();
        let chosen = cx.prompt_for_new_path(&folder, Some(&file_name(&crosshair.name)));
        cx.spawn_in(window, async move |this, cx| {
            let said = match chosen.await {
                Ok(Ok(Some(path))) => match save(&crosshair, path) {
                    Ok(path) => format!("Saved {}.", path.display()),
                    Err(error) => format!("Not saved: {error:#}."),
                },
                Ok(Err(error)) => format!("Can't open the file dialog: {error}"),
                _ => return,
            };
            let _ = this.update(cx, |this, cx| this.say(said, cx));
        })
        .detach();
    }
}

fn file_name(preset: &str) -> String {
    let allowed = |letter: &char| letter.is_alphanumeric() || matches!(letter, ' ' | '-' | '_');
    let name: String = preset.chars().filter(allowed).take(60).collect();
    match name.trim() {
        "" => "Crosshair.png".into(),
        name => format!("{name}.png"),
    }
}

/// Returns where it is, which has `.png` at the end even if `path` doesn't.
fn save(crosshair: &Crosshair, path: PathBuf) -> Result<PathBuf> {
    let is_png = |path: &Path| {
        path.extension()
            .is_some_and(|it| it.eq_ignore_ascii_case("png"))
    };
    let path = if is_png(&path) {
        path
    } else {
        let mut name = OsString::from(path);
        name.push(".png");
        let path = PathBuf::from(name);
        // The dialog only asked about the name without it.
        if path.exists() {
            bail!("{} is there already", path.display());
        }
        path
    };
    let bitmap = Bitmap::of(crosshair).context("the crosshair is empty")?;
    let mut png = std::io::Cursor::new(Vec::new());
    picture(&bitmap).write_to(&mut png, ImageFormat::Png)?;
    fs::write(&path, png.into_inner()).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// With the aim point in the middle, so that it is right when used as a crosshair again.
fn picture(bitmap: &Bitmap) -> RgbaImage {
    let reach = preview::reach(bitmap);
    let frame = bitmap.bounds;
    let mut picture = RgbaImage::new(2 * reach as u32, 2 * reach as u32);
    let rows = bitmap.pixels.chunks(frame.width() as usize);
    for (y, row) in (frame.top + reach..).zip(rows) {
        for (x, pixel) in (frame.left + reach..).zip(row) {
            let gpui::Rgba { r, g, b, a } = preview::straight(*pixel);
            let color = [r, g, b, a].map(|channel| (channel * 255.0).round() as u8);
            picture.put_pixel(x as u32, y as u32, Rgba(color));
        }
    }
    picture
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crosshair::Shapes;

    #[test]
    fn pictures_have_the_aim_point_in_the_middle() {
        let mut crosshair = Crosshair::default();
        crosshair.outline.enabled = false;
        crosshair.lines.top = false;
        crosshair.opacity = 0.5;
        let bitmap = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
        let picture = picture(&bitmap);
        assert_eq!(picture.dimensions(), (24, 24));
        assert_eq!(picture.get_pixel(12, 12).0, [0; 4]);
        assert_eq!(picture.get_pixel(12, 3).0, [0; 4]);
        assert_eq!(picture.get_pixel(12, 20).0, [0, 255, 0, 128]);
        assert_eq!(picture.get_pixel(0, 11).0, [0, 255, 0, 128]);
    }

    #[test]
    fn saving_never_replaces_another_file_unasked() {
        let folder = std::env::temp_dir().join(format!("rustaim-png-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let crosshair = Crosshair::default();
        let saved = save(&crosshair, folder.join("v1.2")).unwrap();
        assert_eq!(saved, folder.join("v1.2.png"));
        assert!(save(&crosshair, folder.join("v1.2")).is_err());
        // The dialog has asked about this one.
        assert!(save(&crosshair, saved).is_ok());
        fs::remove_dir_all(folder).unwrap();
        assert_eq!(file_name("a/b: \"c\""), "ab c.png");
        assert_eq!(file_name("//"), "Crosshair.png");
    }
}
