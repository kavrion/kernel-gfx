//! kernel-gfx: framebuffer, DRM/KMS, input, compositor and text primitives.
//!
//! The crate is `unsafe`-free by construction: it operates on descriptors and
//! caller-provided buffers. The actual MMIO mapping belongs to `kernel-drivers`.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod compositor;
pub mod damage;
pub mod drm;
pub mod fb_surface;
pub mod font;
pub mod framebuffer;
pub mod input;
pub mod rect;
pub mod text;

pub use compositor::{Color, Compositor, Surface, Window};
pub use damage::{DamageList, DamageTracker, MAX_DAMAGE_RECTS};
pub use drm::{
    DrmDevice, DrmError, DumbBuffer, DumbLimits, KmsMode, MockDrm, PageFlip, ScanoutInfo,
};
pub use fb_surface::FbSurface;
pub use font::{GLYPH_COUNT, GLYPH_HEIGHT, GLYPH_WIDTH};
pub use framebuffer::{Framebuffer, GfxError, PixelFormat};
pub use input::key;
pub use input::{
    EVENT_QUEUE_CAPACITY, EventQueue, EventRecord, EventType, InputEvent, KeyAction, Modifiers,
    PushOutcome, ReadOutcome, ascii, key_action, modifier_for_key,
};
pub use input::{key_state, syn};
pub use rect::Rect;
pub use text::{ConsoleSurface, GridError, MAX_COLS, MAX_ROWS, TAB_WIDTH, TextGrid};
