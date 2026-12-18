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
| `vac-adapter.coupler` | Tapered round-to-round hose coupler / reducer with presets (`Festool D27/D36`, `32`, `35`, `38`, `50`, `100 mm`, or custom), outer/inner fit selection, optional center grip collar, and support-free 45° transitions. |
| `vac-adapter.flange` | Round or square hose mounting flange with 4 bolt holes, optional 90° countersinks, 45° base reinforcement flare, and tapered hose spigot. |
| `vac-adapter.blast-gate` | Two-piece printable dust-extraction blast gate (housing with side slot + matching sliding paddle with thumb grip) placed side-by-side on `Z = 0`. |

## Build & Test

```sh
./build.sh
```

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
