# Cider

<p align="center">
  <img src="assets/cider.png" alt="Cider mascot" width="320">
</p>

**The graphical presentation layer for the Malus family.**

Malus is the kernel. Maluk is the system layer. Cider is what you see —
the framebuffer engine and desktop manager — a **library**, not an app.
Applications like [Vintner](https://github.com/SecretPumpkin916/Vintner) build
the actual desktop on top of it.

```
  Cider    framebuffer · windows · desktop      ← this repo
  Maluk    system layer / distribution
  Malus    kernel
```

## Status

The **graphics engine** is complete and tested: canvas primitives,
overlapping windows with focus/Z-order/minimise, hit-testing and a full
repaint path.  The host preview renders a real desktop to `cider.ppm`.

The **VBE linear framebuffer backend** (`src/lfb.rs`) is the working display
path: mode 0x105 gives a flat 1024x768x8bpp buffer with one byte per pixel,
so there are no VGA planes to misconfigure.  Malus's BIOS stage-1 sets the
mode in real mode and hands the geometry to the kernel, which paints a
Vintner desktop through it — `mise run desktop-shot` in the Malus repo
captures the guest screen and shows clean, stripe-free windows.

The old **VGA mode 13h backend** (`src/vga13.rs`) remains for reference but
is superseded: its chain-4 plane layout renders as vertical stripes under
QEMU.

## Quick start

```sh
mise trust
mise run test       # 14 engine tests
mise run preview    # renders cider.ppm via examples/preview.rs
```

Open `cider.ppm` directly, or convert it:

```sh
python3 -c "from PIL import Image; Image.open('cider.ppm').save('cider.png')"
```

## Layout

| File | Purpose |
| :--- | :--- |
| `src/gfx_core.rs` | Canvas primitives + window manager (host-testable) |
| `src/lfb.rs` | VBE linear framebuffer backend (8bpp, pitch-aware) |
| `src/vga13.rs` | VGA mode 13h backend (x86_64 only, superseded) |
| `examples/preview.rs` | Host preview: writes a PPM of a sample desktop |

## License

GPL-3.0-only. See [LICENSE](LICENSE).
