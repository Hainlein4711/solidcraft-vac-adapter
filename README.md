# Vac Adapter for SolidCraft

![Vac Adapter overview](images/workshop-card.png)

Parametric vacuum and dust-extraction adapters for [SolidCraft](https://solidcraft.io/): tapered hose couplers and reducers, round and square wall/enclosure flanges, and printable two-piece blast gates. Built as exact native geometry in clean-room Rust/WebAssembly.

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
| `vac-adapter.dust-cap` | Tapered blind cap or plug for unused dust ports with optional pull-tab handle. |
| `vac-adapter.flange` | Round or square hose mounting flange with 4 bolt holes, optional 90° countersinks, 45° base reinforcement flare, and tapered hose spigot. |
| `vac-adapter.blast-gate` | Two-piece printable dust-extraction blast gate (housing with side slot + matching sliding paddle with thumb grip) placed side-by-side on `Z = 0`. |

### Preview (`v0.2.0`)

| 45°/90° Elbow | Y-Splitter | Dust cap |
|---|---|---|
| ![Hose elbow](images/elbow.png) | ![Y-splitter](images/y-splitter.png) | ![Dust cap](images/dust-cap.png) |

## Feedback

Found a bug or missing a hose preset? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-vac-adapter/issues).

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Vac Adapter is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
