# Project Bundle Exporter for SolidCraft

![Project Bundle Exporter overview](images/workshop-card.png)

Export any multi-part [SolidCraft](https://solidcraft.io/) design in one step as a structured **3D-printing project bundle** (`formats@0.2` multi-file exporter): per-body meshes, grouped `BOM.csv`, `PRINT-NOTES.md`, and `manifest.json`.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open **[Project Bundle Exporter on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export)** and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-project-bundle-export
   ```

The plugin runs read-only on a copy of the open design in a WebAssembly sandbox and requests no folder or network permissions.

## Usage (`project-bundle-export.export`)

Choose **File › Export › Export Project Bundle (STL + BOM + Notes)…** and pick a destination folder or `.zip` file:

- **Meshes:** `Include binary STL meshes` (`stl/*.stl`), optional `Include Wavefront OBJ meshes` (`obj/*.obj`), and `Mesh quality` (`Standard`, `Fine`, `Finest`)
- **Documentation:** `Include BOM.csv` (groups identical bodies within `0.1 mm`) and `Include PRINT-NOTES.md`
- **Material & Cost:** `Filament material` (`PLA`, `PETG`, `ABS`, `ASA`, `TPU`), `Effective fill factor`, and `Filament cost (per kg)`

![Sample exported multi-body assembly](images/bundle-overview.png)

## In SolidCraft

![Project Bundle Exporter in SolidCraft](images/in-app.png)

## Build & Test

```sh
./build.sh
```

## Works well with

- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Run printability preflight checks and add heat-set inserts before exporting your project bundle.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Export split bases, lids, and DIN clips together with a ready-to-slice BOM.
- **[Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker)** — Bundle 10-inch or 19-inch panels, trays, and ears into one print-ready folder.
- **[Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery)** — Export mechanical or woodworking assemblies with grouped part dimensions.

## Feedback

Want another export file or BOM column? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-project-bundle-export/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Project Bundle Exporter is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your prints, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
