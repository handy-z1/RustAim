//! The crosshair window.
//!
//! A plain layered window rather than a GPUI one: GPUI redraws at the monitor's
//! refresh rate and keeps a graphics device alive for as long as a window is open.
//! Windows composites this one by itself, so it costs nothing until it changes.

use anyhow::Result;

use crate::{
    config::Crosshair,
    crosshair::Rect,
    monitor::{Monitor, Screen},
    raster::Bitmap,
    win32::{self, LayeredWindow, Signal},
};

pub struct Overlay {
    window: LayeredWindow,
    drawn: Option<Drawn>,
    /// The screen the crosshair is on, unless it is hidden.
    screen: Option<Screen>,
    animated: bool,
}

/// What the window holds, even while it is hidden.
struct Drawn {
    crosshair: Crosshair,
    /// The part of the crosshair that was drawn, relative to the aim point.
    within: Rect,
    /// The top left corner relative to the aim point, or `None` if there is nothing to see.
    corner: Option<(i32, i32)>,
}

impl Overlay {
    /// Creates the window hidden; [`Self::update`] places and shows it.
    pub fn new(instance: &str, on_signal: impl Fn(Signal) + Send + Sync + 'static) -> Result<Self> {
        Ok(Self {
            window: LayeredWindow::new(instance, on_signal)?,
            drawn: None,
            screen: None,
            animated: false,
        })
    }

    /// Makes the next [`Self::update`] draw again, even if it is the same crosshair.
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// Shows `crosshair` at the centre of `monitor`, or hides the window. Only draws what
    /// the window doesn't hold already.
    pub fn update(&mut self, crosshair: &Crosshair, monitor: Monitor, visible: bool) -> Result<()> {
        self.screen = None;
        if !visible {
            self.window.hide();
            return Ok(());
        }
        let screen = win32::screen(monitor)?;
        match self.draw(crosshair, screen)? {
            Some(corner) => self.window.show(corner)?,
            None => self.window.hide(),
        }
        self.screen = Some(screen);
        Ok(())
    }

    /// Shows the next picture of a crosshair that moves, where the last one was.
    pub fn next(&mut self, crosshair: &Crosshair) -> Result<()> {
        let Some(screen) = self.screen else {
            return Ok(());
        };
        let was_there = self.drawn.as_ref().is_some_and(|it| it.corner.is_some());
        match self.draw(crosshair, screen)? {
            Some(corner) if !was_there => self.window.show(corner)?,
            Some(_) => {}
            None => self.window.hide(),
        }
        Ok(())
    }

    /// Turns on the signal for the next picture, which takes a little CPU.
    pub fn animate(&mut self, on: bool) {
        if self.animated != on {
            self.animated = on;
            self.window.animate(on);
        }
    }

    /// Returns where the window's top left corner belongs, or `None` if there is nothing to see.
    fn draw(&mut self, crosshair: &Crosshair, screen: Screen) -> Result<Option<(i32, i32)>> {
        let (x, y) = screen.centre();
        let aim = (x + crosshair.offset_x, y + crosshair.offset_y);
        let place = |(left, top): (i32, i32)| (aim.0 + left, aim.1 + top);
        let within = Rect {
            left: screen.left - aim.0,
            top: screen.top - aim.1,
            right: screen.right - aim.0,
            bottom: screen.bottom - aim.1,
        };

        let drawn = self
            .drawn
            .take_if(|drawn| drawn.crosshair == *crosshair && drawn.within == within);
        let drawn = match drawn {
            Some(drawn) => drawn,
            None => {
                let bitmap = Bitmap::of_within(crosshair, within);
                let corner = bitmap.as_ref().map(|it| (it.bounds.left, it.bounds.top));
                if let (Some(bitmap), Some(corner)) = (&bitmap, corner) {
                    self.window.draw(bitmap, place(corner))?;
                }
                Drawn {
                    crosshair: crosshair.clone(),
                    within,
                    corner,
                }
            }
        };
        let corner = drawn.corner.map(place);
        self.drawn = Some(drawn);
        Ok(corner)
    }
}
