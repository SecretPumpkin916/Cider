# Cider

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

The **VGA mode 13h backend** is experimental: framebuffer writes produce
correct colours, but QEMU currently renders vertical stripes (VGA timing/
plane configuration unresolved).  A future VBE linear-framebuffer backend
will sidestep the plane mechanics entirely.

## Quick start

```sh
mise trust
mise run test       # 8 engine tests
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
| `src/vga13.rs` | VGA mode 13h backend (x86_64 only, experimental) |
| `examples/preview.rs` | Host preview: writes a PPM of a sample desktop |

## License

GPL-3.0-only. See [LICENSE](LICENSE).
