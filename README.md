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

- **Meshes:** `Include binary STL meshes` (`stl/*.stl`), optional `Include Wavefront OBJ meshes` (`obj/*.obj`), and `Mesh quality` (`Standard`, `Fine`, `Finest`). SolidCraft gives a plugin at most 16384 triangles per body: a more detailed body gets a coarser mesh, at most 0.2 mm off, and `PRINT-NOTES.md` names it
- **Documentation:** `Include BOM.csv` (groups bodies of equal size within `0.1 mm` and names each of them, since a left and a right part measure the same) and `Include PRINT-NOTES.md`
- **Material & Cost:** `Filament material` (`PLA`, `PETG`, `ABS`, `ASA`, `TPU`), `Effective fill factor`, and `Filament cost (per kg)`

![Sample exported multi-body assembly](images/bundle-overview.png)

## Build & Test

```sh
./build.sh
```

## Works well with

- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Run printability preflight checks and add heat-set inserts before exporting your project bundle.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Export split bases, lids, and DIN clips together with a ready-to-slice BOM.
- **[Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker)** — Bundle 10-inch or 19-inch panels, trays, and ears into one print-ready folder.
- **[Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery)** — Export mechanical or woodworking assemblies with grouped part dimensions.
- **[Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts)** — A box full of trays is a typical bundle.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Want another export file or BOM column? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-project-bundle-export/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Project Bundle Exporter is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your prints, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
