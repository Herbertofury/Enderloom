//! Enderloom's split workspace. The browser supplies page pixels, never host commands.
#![forbid(unsafe_code)]

mod surface;
pub use surface::{Capture, SurfaceError, Ticket, FRAME_BYTES, FRAME_SHA256};

use std::sync::Arc;

pub const DIVIDER: u32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Content,
    Divider,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    StepLeft,
    StepRight,
    LargeLeft,
    LargeRight,
    Home,
    End,
    Reset,
    Swap,
    Escape,
}

/// Save only committed edits. An interrupted preview never asks the host to persist it.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Update {
    pub redraw: bool,
    pub save: bool,
    pub focus: Option<Focus>,
}

struct Drag {
    pointer: u32,
    start_x: i32,
    original: u32,
    pending: u32,
    focus: Focus,
}

/// One per workspace. Replace on navigation, detach or ownership change.
/// Coordinates are physical pixels provided by the native host.
pub struct Split {
    available: u32,
    left: u32,
    browser: Side,
    drag: Option<Drag>,
    // A new identity for every rendered layout, even after returning to the same ratio.
    epoch: Arc<()>,
}

impl Split {
    pub fn new(width: u32, ratio: f64, browser: Side) -> Option<Self> {
        let available = width.checked_sub(DIVIDER)?;
        if !(320..=16_384).contains(&available) || !ratio.is_finite() {
            return None;
        }
        let mut split = Self {
            available,
            left: 0,
            browser,
            drag: None,
            epoch: Arc::new(()),
        };
        split.left = split.at_ratio(ratio);
        Some(split)
    }

    fn clamp(&self, left: i64) -> u32 {
        let min = (self.available * 42 / 100).clamp(160, 260);
        left.clamp(i64::from(min), i64::from(self.available - min)) as u32
    }

    fn at_ratio(&self, ratio: f64) -> u32 {
        self.clamp((ratio * f64::from(self.available)).round() as i64)
    }

    pub fn left(&self) -> u32 {
        self.left
    }
    pub fn browser(&self) -> Side {
        self.browser
    }
    pub fn saved_ratio(&self) -> f64 {
        let committed = self.drag.as_ref().map_or(self.left, |d| d.original);
        f64::from(committed) / f64::from(self.available)
    }

    fn position(&mut self, left: u32) -> bool {
        if self.left == left {
            return false;
        }
        self.left = left;
        self.invalidate_surface();
        true
    }

    pub fn begin(&mut self, pointer: u32, screen_x: i32, focus: Focus) -> bool {
        if self.drag.is_some() {
            return false;
        }
        self.drag = Some(Drag {
            pointer,
            start_x: screen_x,
            original: self.left,
            pending: self.left,
            focus,
        });
        true
    }

    /// Keep one target until the next paint, based on the fixed screen anchor.
    pub fn moved(&mut self, pointer: u32, screen_x: i32) {
        let Some(d) = &self.drag else {
            return;
        };
        if d.pointer != pointer {
            return;
        }
        let pending =
            self.clamp(i64::from(d.original) + i64::from(screen_x) - i64::from(d.start_x));
        if let Some(d) = &mut self.drag {
            d.pending = pending;
        }
    }

    pub fn preview(&mut self) -> Update {
        let Some(d) = &self.drag else {
            return Update::default();
        };
        Update {
            redraw: self.position(d.pending),
            ..Update::default()
        }
    }

    pub fn release(&mut self, pointer: u32, screen_x: i32) -> Update {
        self.moved(pointer, screen_x);
        let Some(d) = self.drag.take_if(|d| d.pointer == pointer) else {
            return Update::default();
        };
        Update {
            redraw: self.position(d.pending),
            save: d.original != d.pending,
            focus: Some(Focus::Content),
        }
    }

    /// Pointer cancellation and lost capture have no authoritative drop coordinates.
    pub fn cancel(&mut self, pointer: u32) -> Update {
        let Some(d) = self.drag.take_if(|d| d.pointer == pointer) else {
            return Update::default();
        };
        Update {
            redraw: self.position(d.original),
            save: false,
            focus: Some(d.focus),
        }
    }

    pub fn blur(&mut self) -> Update {
        let Some(d) = self.drag.take() else {
            return Update::default();
        };
        Update {
            redraw: self.position(d.original),
            ..Update::default()
        }
    }

    pub fn key(&mut self, key: Key) -> Update {
        if let Some(d) = &self.drag {
            return if key == Key::Escape {
                self.cancel(d.pointer)
            } else {
                Update::default()
            };
        }
        let ratio = self.saved_ratio();
        let next = match key {
            Key::StepLeft => ratio - 0.02,
            Key::StepRight => ratio + 0.02,
            Key::LargeLeft => ratio - 0.08,
            Key::LargeRight => ratio + 0.08,
            Key::Home => 0.25,
            Key::End => 0.75,
            Key::Reset => 0.50,
            Key::Swap => {
                self.browser = match self.browser {
                    Side::Left => Side::Right,
                    Side::Right => Side::Left,
                };
                self.invalidate_surface();
                return Update {
                    redraw: true,
                    save: true,
                    focus: Some(Focus::Divider),
                };
            }
            Key::Escape => return Update::default(),
        };
        let changed = self.position(self.at_ratio(next));
        Update {
            redraw: changed,
            save: changed,
            focus: Some(Focus::Divider),
        }
    }
}
