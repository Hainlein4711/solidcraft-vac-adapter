# Vac Adapter for SolidCraft

![Vac Adapter overview](images/workshop-card.png)

Parametric vacuum and dust-extraction adapters for [SolidCraft](https://solidcraft.io/): tapered hose couplers and reducers, rectangular-to-round port transitions, 45°/90° elbows, Y-splitters, dust caps, round and square wall/enclosure flanges, printable two-piece blast gates, and threaded pipe adapters between G, NPT and garden hose threads and hose barbs. Built as exact native geometry in clean-room Rust/WebAssembly.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open Vac Adapter on [SolidCraft Workshop](https://workshop.solidcraft.io) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-vac-adapter
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

| Tool | Description |
|---|---|
| `vac-adapter.coupler` | Tapered round-to-round hose coupler / reducer with presets (`Festool D27/D36`, `Makita 28`, `32`, `35`, `38`, `HT-40`, `50`, `63.5`, `100 mm`, or custom), outer/inner fit selection, optional center grip collar, and support-free 45° transitions. |
| `vac-adapter.elbow` | Parametric `45°` or `90°` hose elbow with independent port presets and fits. Different sizes meet in a 45° cone below a round bend, and both sleeves keep their full length. |
| `vac-adapter.y-splitter` | 1-to-2 dust-extraction Y-splitter (`25°`–`45°`) printable upright without supports. |
| `vac-adapter.rect-to-round` | Transition from a flat rectangular port (table saw, bandsaw, floor nozzle) to a round hose: an exact loft with a lofted bore, sleeves at both ends, printable upright with the rectangular port on `Z = 0`. |
| `vac-adapter.dust-cap` | Tapered blind cap or plug for unused dust ports with optional pull-tab handle. |
| `vac-adapter.flange` | Round or square hose mounting flange with 4 bolt holes, optional 90° countersinks, 45° base reinforcement flare, and tapered hose spigot. |
| `vac-adapter.blast-gate` | Two-piece printable dust-extraction blast gate (housing with side slot + solid sliding paddle with thumb grip) placed side-by-side on `Z = 0`. Push the paddle in to close the gate, pull it out to open it. Nothing holds the paddle in the slot, so it comes out if you pull it all the way. |
| `vac-adapter.pipe-adapter` | Adapter between two pipe threads, or a pipe thread and a hose barb: `G` (BSPP) and `NPT` from `1/8` to `1`, the US garden hose thread `3/4-11.5`, each male or female, with a hex grip and a bore through the part. |
| `vac-adapter.edit-last` | **Edit Last Part** — Reopens the dialog of the last created vacuum adapter pre-filled with its previous parameters. |
| `vac-adapter.save-defaults` | **Save Defaults** — Saves your wall thickness, custom hose diameter, blast-gate slide clearance and thread clearance. The other tools start with these values in every design; a value outside a tool's range is skipped there. |

### Flow section in the dialog

New in 0.7.0. While you set up a part, its dialog shows the bore you get, below **Wall thickness** (for the pipe adapter below **Bore (0 = widest)**):

| Tool | Shown |
|---|---|
| `coupler`, `elbow`, `flange` | Diameter and area of the narrowest bore, and which end has it if the two differ. |
| `y-splitter` | The main bore, one branch's bore, and both branches together as a share of the main bore. |
| `rect-to-round` | The area of the rectangular port's bore and of the hose's bore. |
| `blast-gate` | The bore with the paddle pulled out. |
| `pipe-adapter` | The bore through the part. |

The values follow exactly from the part's dimensions. They are areas, not a pressure drop, which also depends on your air flow. A dust cap has no bore and shows nothing.

### Rectangular-to-round transition

| Parameter | Default | What it sets |
|---|---|---|
| `port_width`, `port_height` | `100` × `30 mm` | The rectangular port's size (`5`–`300 mm` each). |
| `port_fit` | `inner` | `inner`: the port slides into the adapter (the size is the bore); `outer`: the adapter slides into the port (the size is the outside). |
| `corner_radius` | `3 mm` | The port's corner radius; `0` for sharp corners, otherwise at least `0.5 mm` and at most half the shorter port side less `0.5 mm`. |
| `port_sleeve_length` | `30 mm` | Length of the straight rectangular sleeve (`10`–`120 mm`). |
| `hose_preset`, `hose_diameter` | `50 mm shop vac` | The round end: any hose preset above, or `custom` with `hose_diameter` (`10`–`200 mm`). |
| `hose_fit` | `outer` | `outer`: the hose slides over the adapter; `inner`: the hose inserts into it. |
| `hose_sleeve_length` | `35 mm` | Length of the round sleeve (`12`–`120 mm`). |
| `transition_length` | `0` (auto) | Length of the lofted transition. `0` picks the shortest whole millimetre whose walls lean at most 45° from vertical (at least `10 mm`); a set length must be at least `5 mm`. A length that makes the walls steeper is built anyway and the reply says so: `support_free: false`, `wall_angle_deg` and the length needed in `notes`. |
| `wall` | `2.4 mm` | Wall thickness (`1.2`–`10 mm`); each bore must stay at least `4 mm` wide. |

The reply names the body and gives `transition_length`, `wall_angle_deg` (the steepest lean of the transition's walls from vertical), `support_free` and `total_height`.

### Threaded pipe adapter

![Threaded pipe adapters](images/pipe-adapter.png)

Threads are cut as real geometry, ready to print. The defaults make a `G 3/4` female end for a garden tap with a barb for a 13 mm hose.

> **Not test-printed yet.** Dimensions and closed bodies are checked in the model, but fit and leak tightness are not. Print a test piece and check it for leaks first. Do not use these parts for gas, drinking water or a line under constant pressure.

| Parameter | Default | What it sets |
|---|---|---|
| `connection_a`, `connection_b` | `thread`, `barb` | What each end is. At least one end must be a thread; for a barb on both ends use Hose Barb in [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit). |
| `thread_a`, `thread_b` | `g-3/4`, `g-1/2` | The thread: `g-1/8` to `g-1`, `npt-1/8` to `npt-1`, or `garden-hose`. |
| `gender_a`, `gender_b` | `female`, `male` | `male`: thread on the outside; `female`: thread on the inside. |
| `thread_length_a`, `thread_length_b` | `0` (auto) | Length of a male thread, or the depth of a female end down to its seat (`6`–`60 mm`). If your tap does not reach the washer, make the female end shallower. |
| `hose_a`, `hose_b` | `13 mm` | The hose's inside diameter (`4`–`50 mm`). |
| `clearance` | `0.2 mm` | Gap added to the thread on each side (`0`–`0.4 mm`), so the diameter changes by twice as much. NPT is tapered and always cut at its nominal size. |
| `wall` | `2 mm` | Wall thickness (`1.2`–`10 mm`). |
| `bore` | `0` (widest) | The bore through the part; `0` takes the widest one that keeps the wall. |
| `hex_size` | `0` (auto) | The hex across its flats. |
| `barbs` | `3` | Barbs on a hose end (`1`–`6`). |

- **Sealing:** G and garden hose threads do not seal by themselves. A female end has a flat seat with room for a 2.5 mm washer. Wrap male NPT threads in PTFE tape.
- **Printing:** the part stands as it prints. A female end goes up, so its seat prints cleanly without support. With two female ends the lower seat faces down and needs support; the reply says so with `support_free: false`.
- Cutting two threads takes a few seconds.

## In SolidCraft

![Vac Adapter in SolidCraft](images/in-app.png)

### Preview (`v0.3.0`)

| Rect-to-round transition |
|---|
| ![Rectangular-to-round port transition](images/rect-to-round.png) |

### Preview (`v0.2.0`)

| 45°/90° Elbow | Y-Splitter | Dust cap |
|---|---|---|
| ![Hose elbow](images/elbow.png) | ![Y-splitter](images/y-splitter.png) | ![Dust cap](images/dust-cap.png) |

## Ready-made model

Need exactly 35 mm to 50 mm? The [35 mm to 50 mm Vacuum Adapter, 45° Elbow & Pipe Clamp](https://workshop.solidcraft.io/model/hainlein/35-mm-to-50-mm-vacuum-adapter-45-elbow-pipe-clamp) on the Workshop is ready to download, without the plugin. For any other size, use the tools above.

## Works well with

- **[Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets)** — Clamp hoses and dust pipes to benches or walls using parametric U-saddles.
- **[Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts)** — Hang spare nozzles, adapters, and blast gates on SKÅDIS, openGrid, or French cleats.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Add hose barbs, printable chamfers, and test tolerances for snug press fits.
- **[Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)** — Adapters from a 40 to 140 mm fan to a round duct.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a bug or missing a hose preset? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-vac-adapter/issues). Every comment is read and answered.

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Vac Adapter is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
