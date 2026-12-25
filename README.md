# Vac Adapter for SolidCraft

![Vac Adapter overview](images/workshop-card.png)

Parametric vacuum and dust-extraction adapters for [SolidCraft](https://solidcraft.io/): tapered hose couplers and reducers, rectangular-to-round port transitions, 45°/90° elbows, Y-splitters, dust caps, round and square wall/enclosure flanges, and printable two-piece blast gates. Built as exact native geometry in clean-room Rust/WebAssembly.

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
| `vac-adapter.elbow` | Parametric `45°` or `90°` mitered hose elbow with independent port presets and fits. |
| `vac-adapter.y-splitter` | 1-to-2 dust-extraction Y-splitter (`25°`–`45°`) printable upright without supports. |
| `vac-adapter.rect-to-round` | Transition from a flat rectangular port (table saw, bandsaw, floor nozzle) to a round hose: an exact loft with a lofted bore, sleeves at both ends, printable upright with the rectangular port on `Z = 0`. |
| `vac-adapter.dust-cap` | Tapered blind cap or plug for unused dust ports with optional pull-tab handle. |
| `vac-adapter.flange` | Round or square hose mounting flange with 4 bolt holes, optional 90° countersinks, 45° base reinforcement flare, and tapered hose spigot. |
| `vac-adapter.blast-gate` | Two-piece printable dust-extraction blast gate (housing with side slot + matching sliding paddle with thumb grip) placed side-by-side on `Z = 0`. |
| `vac-adapter.save-defaults` | **Save Defaults** | Stores your preferred wall thickness, fit clearance, and custom hose diameter in SolidCraft user storage. |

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
