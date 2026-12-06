// SPDX-License-Identifier: GPL-3.0-only
//! # Linear framebuffer backend (VBE 2.0, 8bpp)
//!
//! Mode 13h writes to `0xA0000` with four memory planes and a chain-4
//! configuration that QEMU renders as vertical stripes.  VBE mode 0x105
//! gives a flat 1024x768 8bpp buffer in high memory: one byte per pixel,
//! no planes, no bank switching.  This backend just needs the base address
//! and the scanline pitch (which may exceed the visible width).
//!
//! The maths is separated from the hardware on purpose: `offset` is pure
//! and tested on the host, while `paint` is `unsafe` and only writes to a
//! caller-provided physical pointer.  A host renderer can therefore use the
//! exact same desktop policy without booting anything.

use crate::gfx_core::Desktop;

/// Geometry of a linear 8bpp framebuffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    pub base: usize,
    pub pitch: usize,
    pub width: usize,
    pub height: usize,
}

impl Geometry {
    /// Byte offset of pixel `(x, y)`.  Row stride is `pitch`, never `width`.
    /// Returns `None` outside the visible area.
    pub fn offset(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y * self.pitch + x)
    }

    /// Total bytes the buffer must cover (last visible row included).
    pub fn span(&self) -> usize {
        if self.height == 0 { 0 } else { (self.height - 1) * self.pitch + self.width }
    }
}

/// Paint a desktop through a sink, addressing a linear buffer by `Geometry`.
/// Kept host-testable: the caller decides where the byte actually goes.
pub fn paint_into<C: FnMut(usize, u8)>(
    desktop: &mut Desktop,
    g: Geometry,
    mut put: C,
) -> Result<(), crate::gfx_core::Error> {
    desktop.paint(|x, y, c| {
        if let Some(off) = g.offset(x, y) {
            put(off, c);
        }
    })
}

/// Write a pixel into real physical memory.
///
/// # Safety
/// `g.base` must point to `g.span()` writable, identity-mapped bytes and no
/// other code may race on the same addresses.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub unsafe fn put_physical(g: Geometry, x: usize, y: usize, colour: u8) {
    if let Some(off) = g.offset(x, y) {
        (g.base as *mut u8).add(off).write_volatile(colour);
    }
}

/// Paint a desktop straight into a linear framebuffer.
///
/// # Safety
/// Same aliasing/mapping requirement as `put_physical`.
#[cfg(target_arch = "x86_64")]
pub unsafe fn paint(desktop: &mut Desktop, g: Geometry) {
    let _ = desktop.paint(|x, y, c| put_physical(g, x, y, c));
}

#[cfg(not(target_arch = "x86_64"))]
pub unsafe fn put_physical(_: Geometry, _: usize, _: usize, _: u8) {}
#[cfg(not(target_arch = "x86_64"))]
pub unsafe fn paint(_: &mut Desktop, _: Geometry) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx_core::{colour, Rect};

    fn g() -> Geometry {
        Geometry { base: 0xE000_0000, pitch: 1280, width: 1024, height: 768 }
    }

    #[test]
    fn offset_uses_pitch() {
        assert_eq!(g().offset(0, 0), Some(0));
        assert_eq!(g().offset(7, 3), Some(3 * 1280 + 7));
    }

    #[test]
    fn offset_rejects_out_of_bounds() {
        assert_eq!(g().offset(1024, 0), None);
        assert_eq!(g().offset(0, 768), None);
    }

    #[test]
    fn span_covers_last_row() {
        assert_eq!(g().span(), 767 * 1280 + 1024);
    }

    #[test]
    fn tight_pitch_span() {
        let tight = Geometry { base: 0, pitch: 320, width: 320, height: 200 };
        assert_eq!(tight.span(), 320 * 200);
    }

    #[test]
    fn paint_writes_through_geometry() {
        let mut d = Desktop::new();
        d.open(b"Win", Rect::new(2, 2, 4, 3), colour::BLUE).unwrap();
        let mut buf = [0u8; 10 * 20];
        let geo = Geometry { base: 0, pitch: 10, width: 10, height: 20 };
        paint_into(&mut d, geo, |off, c| buf[off] = c).unwrap();
        // row 2 starts at byte 20 in a pitch-10 buffer, not at byte 2*10
        // by accident — same here, but the next test proves pitch matters.
        assert_eq!(buf[2 * 10 + 2], colour::BRIGHT, "focused border pixel");
    }

    #[test]
    fn paint_respects_padding() {
        let mut d = Desktop::new();
        d.open(b"Win", Rect::new(1, 1, 2, 2), colour::GREEN).unwrap();
        let mut buf = [0u8; 8 * 4];
        let geo = Geometry { base: 0, pitch: 8, width: 2, height: 4 };
        paint_into(&mut d, geo, |off, c| buf[off] = c).unwrap();
        // (1,1) is at 1*8 + 1 = 9; if code used width it would be 3.
        assert_eq!(buf[9], colour::BRIGHT);
        assert_eq!(buf[3], 0, "padding byte must stay untouched");
    }
}
