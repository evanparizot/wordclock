# Building the clock face

How to turn the generated face into a physical one: cut vinyl letters mounted on acrylic,
in front of the LED board.

## The face files

Every firmware build writes these to `firmware/target/thumbv7em-none-eabihf/<debug|release>/layouts/`,
for the layout being built and every other layout in `layouts/`:

| File | Use |
|---|---|
| `<name>.svg` | The face as seen from the front. For vinyl applied to the **front** of the acrylic, or for printing |
| `<name>-mirrored.svg` | Flipped left to right. For vinyl applied to the **back** of clear acrylic, so it reads correctly from the front |
| `<name>.txt` | The report: the printed face as text, every sentence from midnight, events |

Without building the firmware (from `tools/layout/`):

```bash
cargo run --bin layout-report -- ../../layouts/default.toml --svg default.svg --mirrored-svg default-mirrored.svg
```

Each SVG is the real size (350 mm square) and has three Inkscape layers:

| Layer | Shown | Contents |
|---|---|---|
| Face (print) | yes | Black square with the letters knocked out. For printing on transparency film |
| Letters | hidden | The 256 letters as text, plus the 4 minute dots and the light-sensor hole as circles. **This is the layer to cut** |
| Guides | hidden | Board outline, 20 mm cell grid, a circle at each LED centre, the minute dots numbered +1 to +4, and the light-sensor hole |

Size, letter spacing and font come from the `[face]` section of `layouts/default.toml`. The
defaults are measured from the `wordclock-r1` PCB: 16 × 16 LEDs at a 20 mm pitch, centred on a
350 mm board, first LED centre 25 mm from each edge.

**Minute dots.** The four white minute LEDs (+1 to +4 past the five) sit in the corners, one each, numbered
clockwise from the top-left as seen from the front. The face has a 4 mm round hole for each, centred
7.5 mm from both edges: the middle of the 15 mm border outside the letter cells. Set with
`minute_dots`, `minute_dot_diameter_mm` and `minute_dot_inset_mm` in `[face]`; the build refuses
dots that don't fit in the border. Each dot needs its own light chamber behind it so it doesn't
light the neighbouring letters, and the frame must leave the corners visible.

**Light sensor.** A 3 mm hole centred left-to-right in the bottom border, 7.5 mm from the bottom
edge, for the ambient-light sensor behind it (`light_sensor`, `light_sensor_diameter_mm`,
`light_sensor_inset_mm`). Cut the **diffuser away** in front of it (a diffuser would spread the
clock's own light into the sensor), and give it a sealed chamber in the baffle.

## Recommended stack

Front to back:

```
3 mm clear (or lightly smoked) acrylic      smooth, protected front
black blackout vinyl on the BACK of the acrylic   cut from <name>-mirrored.svg
diffuser: 3 mm white opal acrylic, or diffuser film
light baffle grid: 16 × 16 cells, about 10–15 mm deep
PCB with LEDs
```

- **Vinyl on the back.** Fingers and dust can't lift it, and the front looks like plain glass.
  It must be cut from the **mirrored** file.
- **Blackout vinyl.** Ordinary black vinyl can glow faintly in front of bright LEDs. Use vinyl
  sold as blackout or light-blocking, or test a scrap over a lit LED first. Matte vinyl reduces glare.
- **Diffuser.** The LEDs are small points 20 mm apart; without diffusion each letter shows a
  bright dot instead of glowing evenly.
- **Baffle grid.** The most important part. Without walls between cells, light spills into the
  neighbouring letters and unlit words glow faintly. Interlocking strips at the 20 mm pitch work well.

### Simpler option for a first prototype

```
3 mm white opal acrylic, with the vinyl on the FRONT    cut from <name>.svg
light baffle grid
PCB with LEDs
```

No mirroring and no separate diffuser, since the opal acrylic diffuses the light. Unlit letters look white instead of
dark, and the vinyl is exposed on the front, but it has the fewest parts.

### Printed film instead of vinyl

Print the "Face (print)" layer on transparency film at 100% scale. It needs a printer that
gives a truly opaque black (or two stacked prints), and the same diffuser and baffle behind it.

## Cutting the vinyl

1. Open the SVG in Inkscape. Show the **Letters** layer and hide **Face (print)**.
2. Select all letters and run **Path → Object to Path**. Cutter software can't reliably use the
   font, and the letters will only keep their shape once they're paths. Do the same for the outline in **Guides**
   if you want the 350 mm square cut too (useful for lining the vinyl up with the acrylic's edges).
3. Save as plain SVG (or the format your cutter software wants) and cut at **100% scale**.
4. **Weed** (peel away) the letters and keep the background *and* the loose middles of letters such as A, B, D, O,
   P, Q, R. Transfer tape holds those middles in place, so a normal font works and no
   stencil font is needed.

### Material width

The face is 350 mm (13.8 in) and the letters alone span about 310 mm (12.2 in). Most hobby
cutters take 12–13 inch material, so the face may not fit in one piece. Check your cutter's actual cutting width. Options:

- a wider cutter (15 inch and larger models exist), or a local sign shop: the simplest;
- cut only the letter area on wide-enough material and add the border separately;
- split into two pieces: avoid, since the seam shows when the letters are lit.

## Applying the vinyl

1. Remove the acrylic's protective film from the side being covered and clean it with isopropyl alcohol.
2. Apply transfer tape to the weeded vinyl.
3. Apply **wet**: mist the acrylic with water and a drop of soap so the vinyl can slide into
   position, then squeegee the water and bubbles out from the centre outwards. Let it dry before removing the transfer tape.
4. Line it up using the outline cut, or hold it over the board with the LEDs lit.

## Open decisions

- **Front or back application.** This decides which SVG to cut.
- **Font.** The default is DejaVu Sans Bold (falling back to Arial or Helvetica where it isn't installed).
  Convert to paths before cutting so the font choice is fixed. Bold sans-serif letters let the most light through.
- **Status LED.** The r1 board has a 257th LED near the centre, between letter cells (about
  180.6, 182.2 mm from the board's top-left corner). The face covers it unless it gets its own hole.
- **Baffle depth and material.** About 10–15 mm deep. The generator could produce a laser-cut
  baffle file from the same pitch; not built yet.
