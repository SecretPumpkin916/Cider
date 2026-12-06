// SPDX-License-Identifier: GPL-3.0-only
//! Host-side desktop preview: renders a sample desktop to a PPM image.
//! Run `cargo run` then open `cider.ppm` (or convert to PNG) to see it.

use cider::gfx_core::{Desktop, Rect, colour};

fn main() {
    const W: usize = 320;
    const H: usize = 200;
    let mut desk = Desktop::new();
    let _ = desk.open(b"System", Rect::new(20, 24, 130, 80), colour::BLACK);
    let _ = desk.open(b"Files", Rect::new(170, 40, 130, 90), colour::BLUE);
    let _ = desk.open(b"About", Rect::new(60, 110, 200, 70), colour::MAGENTA);
    desk.focus(3).unwrap_or(());

    let mut buf = vec![0u8; W * H];
    let _ = desk.paint(|x, y, c| {
        if x < W && y < H { buf[y * W + x] = c; }
    });

    // PPM (P6) is a trivial uncompressed format every image viewer reads.
    let mut out = Vec::with_capacity(32 + W * H * 3);
    out.extend_from_slice(format!("P6\n{} {}\n255\n", W, H).as_bytes());
    for &idx in &buf {
        let (r, g, b) = palette(idx);
        out.extend_from_slice(&[r, g, b]);
    }
    std::fs::write("cider.ppm", &out).expect("write cider.ppm");
    println!("[cider] desktop rendered: {} windows, {} draws -> cider.ppm",
             desk.count, desk.draws);
}

fn palette(i: u8) -> (u8, u8, u8) {
    const VGA: [(u8, u8, u8); 16] = [
        (0,0,0), (0,0,170), (0,170,0), (0,170,170),
        (170,0,0), (170,0,170), (170,85,0), (170,170,170),
        (85,85,85), (85,85,255), (85,255,85), (85,255,255),
        (255,85,85), (255,85,255), (255,255,85), (255,255,255),
    ];
    VGA[(i as usize) & 15]
}
