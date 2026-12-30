# DIN 332 Centre Holes for SolidCraft

A SolidCraft plugin that cuts a **60° centre hole to DIN 332** into the end of a shaft:

- **Form A**: without protective chamfer
- **Form B**: with a 120° protective chamfer
- **Form C**: with a recessed protective countersink (truncated cone)
- **Form D**: with thread, M3 to M24 (DIN 332-2)

| Form A | Form B |
|---|---|
| ![Form A](docs/form-a.svg) | ![Form B](docs/form-b.svg) |

| Form C | Form D |
|---|---|
| ![Form C](docs/form-c.svg) | ![Form D](docs/form-d.svg) |

![Screenshot](docs/screenshot.png)

## Installation

1. Download `din332-centre-hole.zip` from **Releases**.
2. In SolidCraft (desktop), choose **Settings > Plugins > Install plugin…** and select the ZIP file.

The button **DIN 332** appears in the ribbon under **Model**.

## Usage

1. Click **DIN 332**.
2. **End face**: select the planar end face of the shaft or hexagon. The hole is placed on its axis.
3. Choose the **Form** (each one is shown with a dimensioned sketch) and the **Size**, or for form D the **Thread**, then click **Create centre hole**.

The result is a **Revolve (cut)** with a sketch, for example *Centre hole DIN 332-A 4x8.5*. Form D also
adds a cosmetic **Thread** feature. For the other end of the shaft, run the command again.

## Dimensions used (mm)

### Forms A, B and C

| d1 | d2 | d3 (B) | d4 (C) | d5 (C) | t (A, C) | t (B) |
|---|---|---|---|---|---|---|
| 1 | 2.12 | 3.15 | 4.5 | 5 | 1.9 | 2.2 |
| 1.25 | 2.65 | 4 | 5.3 | 6 | 2.3 | 2.7 |
| 1.6 | 3.35 | 5 | 6.3 | 7.1 | 2.9 | 3.4 |
| 2 | 4.25 | 6.3 | 7.5 | 8.5 | 3.7 | 4.3 |
| 2.5 | 5.3 | 8 | 9 | 10 | 4.6 | 5.4 |
| 3.15 | 6.7 | 10 | 11.2 | 12.5 | 5.9 | 6.8 |
| 4 | 8.5 | 12.5 | 14 | 16 | 7.4 | 8.6 |
| 5 | 10.6 | 16 | 18 | 20 | 9.2 | 10.8 |
| 6.3 | 13.2 | 18 | 22.4 | 25 | 11.5 | 12.9 |
| 8 | 17 | 22.4 | 28 | 31.5 | 14.8 | 16.4 |
| 10 | 21.2 | 28 | 35.5 | 40 | 18.4 | 20.4 |

t is the minimum depth, measured to the tip of the hole. For form C it starts at the bottom of the
recess; the depth b of the recess follows from d4, d5 and its 60° angle. The tip has an angle of 120°.

### Form D

| d1 | d2 | d3 | d4 | t1 | t2 | t3 |
|---|---|---|---|---|---|---|
| M3 | 2.5 | 3.2 | 5.3 | 9 | 12 | 2.6 |
| M4 | 3.3 | 4.3 | 6.7 | 10 | 14 | 3.2 |
| M5 | 4.2 | 5.3 | 8.1 | 12.5 | 17 | 4 |
| M6 | 5 | 6.4 | 9.6 | 16 | 21 | 5 |
| M8 | 6.8 | 8.4 | 12.2 | 19 | 25 | 6 |
| M10 | 8.5 | 10.5 | 14.9 | 22 | 30 | 7.5 |
| M12 | 10.2 | 13 | 18.1 | 28 | 37 | 9.5 |
| M16 | 14 | 17 | 23 | 36 | 45 | 12 |
| M20 | 17.5 | 21 | 28.4 | 42 | 53 | 15 |
| M24 | 21 | 25 | 34.2 | 50 | 63 | 18 |

All depths start at the end face. t2 is the depth of the tap drill hole without its 120° tip, and t4
follows from d3, d4 and the 60° angle. The step from d3 to d2 is at 45°.

**The dimensions were compiled from publicly available tool data and related standards (ISO 866,
IS 2473, IS 2540) and have not been checked against the current editions of DIN 332-1 and DIN 332-2.** The plugin does not
replace the standard. Check critical parts against the original.

## Limitations

- Forms A, B and C with d1 from 1 to 10 mm, form D with coarse threads M3 to M24. No forms R, DR or DS.
- The thread of form D is cosmetic, not modelled.
- The end face must be centred on the axis of a cylinder, a cone (chamfer) or a regular polygon such as a hexagon. A keyway or flat that runs out through the end
  face moves its centre, and the plugin then stops with a message.
- The end face must be larger than the centre hole, without an existing hole in the centre.
- The size is not suggested from the shaft diameter.

## Building from source

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/din332_centre_hole.wasm -o package/din332-centre-hole.wasm
solidcraft-cli plugin test package
```

Then pack `plugin.json`, `din332-centre-hole.wasm`, `icons` and `images` from `package` into a ZIP file.

The sketches are drawn to scale from the plugin's dimensions by `docs/draw.mjs` (Node.js).

Requires SolidCraft **0.68.0** or later (plugin interface `commands@0.2`).

## License

MIT, see [LICENSE](LICENSE).
