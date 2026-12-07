//! kernel-gfx: framebuffer, DRM/KMS, input and compositor primitives.
//!
//! The crate is intentionally `unsafe`-free: it operates on descriptors and
//! caller-provided buffers. The actual MMIO mapping belongs to `kernel-drivers`.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub mod compositor;
pub mod damage;
pub mod drm;
pub mod framebuffer;
pub mod input;
pub mod rect;

pub use compositor::{Color, Compositor, Surface, Window};
pub use damage::{DamageList, DamageTracker, MAX_DAMAGE_RECTS};
pub use drm::{DrmDevice, DumbBuffer, KmsMode};
pub use framebuffer::{Framebuffer, GfxError, PixelFormat};
pub use input::key;
pub use input::{EventType, InputEvent, Modifiers};
pub use rect::Rect;
