// SPDX-License-Identifier: GPL-3.0-only
//! Cider — the graphical presentation layer for the Malus family.
//!
//! Malus is the kernel, Maluk the system layer, Cider the desktop.  This
//! crate holds the framebuffer engine and display backends.  It is
//! no_std-compatible (so a kernel can link it) and host-testable (so we can
//! iterate on windows and drawing without booting anything).

#![no_std]

pub mod gfx_core;
pub mod vga13;
pub mod lfb;
