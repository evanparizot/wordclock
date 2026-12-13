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
| E7 | **Minute LED dots in the four corners** and the **light-sensor hole** at the bottom centre of the border (decided 2026-12-13): holes in the vinyl (dots 4 mm, 7.5 mm from each edge; sensor 3 mm at 175 × 342.5 mm), each with its own sealed light chamber in the baffle. The diffuser is cut away in front of the sensor. The frame or bezel must leave the border's corners and bottom centre visible. No other face openings: the status LEDs are on the back | Decided 2026-12-13 |

## 3. Back

| # | Requirement | Status |
|---|---|---|
| E8 | **Panel-mount USB-C** facing backwards, in a **pocket** near the bottom of the back panel, ≈10–12 mm deep | Decided 2026-12-13 |
| E9 | A **channel** from the pocket to the bottom edge, sized for a 90° USB-C cable, so on a wall the cable turns down and exits at the bottom with the clock still flush. On a stand, a straight cable goes straight out the back | Decided 2026-12-13 |
| E10 | The pocket and channel fit the chosen 90° cable: buy it first. Plug bodies vary, ≈6–8 mm thick and 15–20 mm long past the bend. The channel should only fit the plug one way up, so it guides the cable downward | Decided 2026-12-13 |
| E11 | The panel-mount port is screwed to the enclosure, which takes the plugging force; a short internal USB-C extension runs to the PCB's receptacle (placed near the MCU). Leave room inside for that cable and its plug | Decided 2026-12-13 |
| E12 | Openings or a removable cover for the **3 buttons** (SET, hour/−, minute/+) and the BOOT0 switch, on the back toward the bottom, with labels | Decided 2026-12-13 |
| E13 | A **back plate** covers the PCB (decided 2026-12-13), removable for access to the CR2032 battery (lasts years), the Tag-Connect debug pads and the back-side status LED(s). A small window over the status LEDs is optional | Decided (plate) / Assumed (details) |

## 4. Mounting

| # | Requirement | Status |
|---|---|---|
| E14 | **French cleat** for the wall: a 45° bevelled strip across the upper back of the clock, hooking onto a matching strip screwed to the wall. Keeps the clock level and spreads the load | Decided 2026-12-13 |
| E14a | **Nail or screw option:** a keyhole slot (or notch) in the clock-side cleat at the centre, so the same cleat hangs on a single nail or screw head. Use a picture hook rated for the weight (estimate ≈2–2.5 kg: two 3 mm acrylic sheets ≈0.9 kg, PCB ≈0.36 kg, frame and back) | Decided 2026-12-13 |
| E14b | **Bottom spacers** (bumpers) as thick as the cleat, so the clock hangs parallel to the wall on the cleat or the nail, and the 90° USB cable and buttons have room behind it | Decided 2026-12-13 |
| E15 | **Simple easel stand.** Proposed: a detachable leg whose top has the matching cleat bevel, so it hooks onto the same cleat as the wall; the clock leans back ≈10–15° and rests on its bottom edge on rubber feet. A separate plate stand also works | Decided 2026-12-13 (leg design assumed) |
| E15a | The easel leg must not block the USB pocket or the buttons: put the pocket and channel **off-centre** (e.g. bottom right, seen from the back), clear of a centred leg | Assumed |
| E16 | The PCB is held by 4 mounting holes. They're currently irregular and in the corners, where the minute LEDs go (Issue #10). Proposed: move them to baffle-wall intersections such as (35, 35), (315, 35), (35, 315), (315, 315) mm, so the standoffs hide inside the baffle grid | Open |

## 5. Depth budget (estimate)

| Layer | Depth |
|---|---|
| Acrylic + vinyl | ≈3 mm |
| Diffuser | ≈3 mm |
| Baffle grid | 10–15 mm |
| PCB | 1.6 mm |
| Tallest part on the back of the PCB (CR2032 holder, USB plug of the internal extension) | ≈5–10 mm |
| Back panel, including the USB pocket | ≈3 mm, with the pocket ≈10–12 mm deep (it can sit beside the PCB parts) |
| Clock-side French cleat (outside the box, sets the gap to the wall) | ≈10–19 mm |
| **Total** | **≈30–40 mm** for the box, plus the cleat's 10–19 mm gap to the wall |

## 6. Next steps

1. Buy the 90° USB-C cable and a panel-mount USB-C extension; measure them.
2. ~~Decide the hanging method and the stand~~: French cleat, nail option, easel (2026-12-13). Choose the cleat thickness (sets the spacers, E14b) and the easel angle.
3. Fix the PCB mounting-hole pattern (E16); all face openings are decided (E7).
4. Model the enclosure around the board outline and the face stack.
