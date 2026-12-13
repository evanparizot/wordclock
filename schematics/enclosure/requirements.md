# Enclosure requirements (draft)

What the enclosure must do, collected from `FEATURES.md` (M1–M5, D8), the hardware requirements
and `graphics/face-construction.md`. `wordclock.FCStd` in this folder is an empty placeholder; the
design starts from this list.

Status: **Decided** · **Open** · **Assumed** (proposed, not yet confirmed).

## 1. Use

| # | Requirement | Status |
|---|---|---|
| E1 | Works **both** hung flush on a wall **and** standing on a desk or shelf stand | Decided 2026-12-13 |
| E2 | Controls hidden in normal use; reached by tilting the bottom of the clock away from the wall, or by turning it on its stand | Decided 2026-12-13 |
| E3 | Powered from USB-C; no battery for the display | Assumed (FEATURES D6) |

## 2. Front and face

| # | Requirement | Status |
|---|---|---|
| E4 | Face 350 × 350 mm; letters on a 20 mm grid, first LED centre 25 mm from each edge, matching the r1 PCB | Decided |
| E5 | Face stack, front to back: 3 mm clear or smoked acrylic → blackout vinyl (cut from `<name>-mirrored.svg`) → diffuser (3 mm opal acrylic or film) → baffle grid (≈10–15 mm, 16 × 16 cells) → PCB | Assumed (`graphics/face-construction.md`) |
| E6 | Baffle grid clears every LED and the PCB mounting holes, and keeps light from leaking into neighbouring letters | Open (design with the stack) |
| E7 | Openings for the minute LEDs (if kept, FEATURES D3), a light sensor (D4) and the status LED (D9) | Open |

## 3. Back

| # | Requirement | Status |
|---|---|---|
| E8 | **Panel-mount USB-C** facing backwards, in a **pocket** near the bottom of the back panel, ≈10–12 mm deep | Decided 2026-12-13 |
| E9 | A **channel** from the pocket to the bottom edge, sized for a 90° USB-C cable, so on a wall the cable turns down and exits at the bottom with the clock still flush. On a stand, a straight cable goes straight out the back | Decided 2026-12-13 |
| E10 | The pocket and channel fit the chosen 90° cable: buy it first. Plug bodies vary, ≈6–8 mm thick and 15–20 mm long past the bend. The channel should only fit the plug one way up, so it guides the cable downward | Decided 2026-12-13 |
| E11 | The panel-mount port is screwed to the enclosure, which takes the plugging force; a short internal USB-C extension runs to the PCB's receptacle (placed near the MCU). Leave room inside for that cable and its plug | Decided 2026-12-13 |
| E12 | Openings or a removable cover for the **3 buttons** (SET, hour/−, minute/+) and the BOOT0 switch, on the back toward the bottom, with labels | Decided 2026-12-13 |
| E13 | Access to the CR2032 battery (lasts years, so a removable back panel is enough) and the Tag-Connect debug pads | Assumed |

## 4. Mounting

| # | Requirement | Status |
|---|---|---|
| E14 | Wall hanging method (keyhole slots, French cleat, picture wire, …) that keeps the back flush and leaves the USB channel clear | Open |
| E15 | Stand design (separate easel or cradle, or fold-out legs) that leaves the USB pocket reachable and keeps the clock stable | Open |
| E16 | The PCB is held by its 4 M4 mounting holes. Their positions are currently irregular (Issue #10); fix them on a regular pattern before the enclosure is drawn | Open |

## 5. Depth budget (estimate)

| Layer | Depth |
|---|---|
| Acrylic + vinyl | ≈3 mm |
| Diffuser | ≈3 mm |
| Baffle grid | 10–15 mm |
| PCB | 1.6 mm |
| Tallest part on the back of the PCB (CR2032 holder, USB plug of the internal extension) | ≈5–10 mm |
| Back panel, including the USB pocket | ≈3 mm, with the pocket ≈10–12 mm deep (it can sit beside the PCB parts) |
| **Total** | **≈30–40 mm** |

## 6. Next steps

1. Buy the 90° USB-C cable and a panel-mount USB-C extension; measure them.
2. Decide the hanging method (E14) and the stand (E15).
3. Fix the PCB mounting-hole pattern (E16) and settle the minute LED, light sensor and status LED openings (E7).
4. Model the enclosure around the board outline and the face stack.
