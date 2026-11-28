<h1 align="center">Vectorworks Landmark 2026 - Landscape BIM and Site Design for Windows 10/11</h1>

<p align="center"><i>A BIM authoring environment for landscape architects, site planners, and grading designers working on Windows 10 and 11. This page documents requirements, configuration paths, keyboard shortcuts, command-line flags, and fixes for common issues in the Landmark 2026 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1668b0?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Vectorworks Landmark 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sandersxiang.github.io/vectorworks-landmark-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vectorworks Landmark 2026 is the landscape-specific edition of the Vectorworks BIM platform, built around site modeling, terrain grading, and planting documentation. The sections below target administrators and power users who configure, script, or support the desktop application.

### What It Does

Combines BIM object data with terrain modeling tools to produce grading plans, planting schedules, irrigation layouts, and construction documents from a single 2D/3D model. Surfaces, site modifiers, and plant objects carry data that flows into worksheets and tags.

### Who It Is For

Landscape architects, site planners, and civil-adjacent designers who need coordinated plan, section, and 3D deliverables. Also relevant to CAD managers deploying the app across a studio and scripting reproducible standards.

### What Ships in the Build

The Windows installer delivers the Vectorworks application, the Landmark and Fundamentals tool sets, a resource library of plants and site objects, Renderworks rendering, and the Vectorworks Scripting engine with Python and VectorScript support.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | Intel Core i5 or AMD Ryzen 5, SSE4.2 | Intel Core i7/i9 or AMD Ryzen 7/9, 3.5 GHz+ |
| RAM | 8 GB | 32 GB (16 GB for large site models) |
| GPU or display | DirectX 11, 1 GB VRAM, 1920x1080 | DirectX 12, 4 GB+ VRAM, 2560x1440 or higher |
| Storage | 25 GB free, SSD | 60 GB free on NVMe SSD |
| Terrain model size | Single site under 5 acres | Multi-site models over 5 acres with grading stack |

## Key Features

* **Site Model from Source Data** , builds terrain from survey points, stake objects, and imported geometry, then generates contours and cut/fill volumes.
* **Grading and Site Modifiers** , applies pads, slopes, and retaining-edge modifiers to reshape the terrain surface without rebuilding it.
* **Plant Objects with Data** , places parametric plant symbols that carry botanical data into schedules, tags, and planting plans.
* **Irrigation and Water Management** , lays out drip, spray, and valve symbols with hydraulic data attached to worksheets.
* **Landmark Worksheets** , reports planting quantities, areas, and cost data from object records rather than manual counts.
* **Renderworks Rendering** , produces shaded, hidden-line, and photorealistic views directly from the site model.
* **Python and VectorScript** , automates object placement, worksheet generation, and drawing standards from the built-in script editor.
* **Data Exchange** , imports and exports DWG, IFC, LandXML, and PDF for coordination with civil and architectural teams.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Nemetschek\Vectorworks\2026\` | Per-user preferences, workspaces, and library favorites |
| `%LOCALAPPDATA%\Nemetschek\Vectorworks\2026\` | Cached resources, thumbnail caches, and render previews |
| `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\` | Shared workgroup standards, templates, and site-wide resource libraries |
| `%APPDATA%\Nemetschek\Vectorworks\2026\Plug-Ins\` | Third-party and custom plug-in installation directory |
| `%LOCALAPPDATA%\Nemetschek\Vectorworks\2026\Logs\` | Application logs and diagnostic output |
| `%USERPROFILE%\Documents\Vectorworks\2026\` | User-created content, saved scripts, and default document templates |

| Setting | Default | Notes |
|---------|---------|-------|
| Workspace | Landmark | Swap between Landmark, Fundamentals, and custom workspaces under Tools > Workspaces |
| Auto-save interval | 15 min | Range 5 to 60 minutes; shorter intervals increase disk writes on large site models |
| Undo levels | 40 | Raise to 100 for complex grading edits, at a memory cost |
| Update channel | Standard | Switch between Standard and Early Access under Help > Check for Updates |
| Telemetry | Enabled | Disable under Preferences > Session for offline or privacy-restricted deployments |
| Log level | Info | Raise to Debug via the support preferences pane for troubleshooting |
| Render cache location | `%LOCALAPPDATA%` | Redirect to a fast SSD for large Renderworks scenes |

## Format Comparison

| Format | Direction | Geometry fidelity | Max useful site size | Best for |
|--------|-----------|-------------------|----------------------|----------|
| VWX (native) | In/Out | Full, including object records | Unlimited | Archiving, internal rounds, data-rich deliverables |
| DWG | In/Out | 2D and 3D, layer mapping required | ~50 acres per sheet set | Civil and architectural coordination |
| IFC | In/Out | Model data and classification | Unlimited | BIM federation and clash review |
| LandXML | Import | Terrain and surface data only | Large survey surfaces | Bringing in civil terrain surfaces |
| PDF | Export | Vector and raster flattening | Sheet-based | Issued construction documents |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Fit to objects | Ctrl+Alt+A |
| Zoom in / Zoom out | Ctrl+= / Ctrl+- |
| Select All | Ctrl+A |
| Duplicate in place | Ctrl+D |
| Offset object | Ctrl+Shift+O |
| Rotate 90 degrees | Ctrl+L |
| Send to front / back | Ctrl+Shift+] / Ctrl+Shift+[ |
| Toggle snap to grid | Ctrl+Shift+G |
| Open Resource Manager | Ctrl+Shift+R |
| Run script | Ctrl+Shift+U |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-Open` | file path | Launch Vectorworks and open the specified VWX or DWG file |
| `-Run` | script path | Execute a VectorScript or Python script at startup |
| `-NoUI` | none | Run headless for batch operations and scripted exports |
| `-Export` | format | Export the opened document to PDF, DWG, or IFC on startup |
| `-Workspace` | name | Load a specific workspace instead of the last-used one |
| `-Template` | path | Use a specified template for new documents |
| `-Log` | verbose | Enable verbose logging to the Logs directory |
| `-License` | server host | Point the client at a license server for network licensing |

```bash
"C:\Program Files\Vectorworks 2026\Vectorworks.exe" -Open "D:\jobs\site.vwx" -Export PDF -Log verbose
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | File could not be opened |
| 2 | Script execution error |
| 3 | License check failed |
| 4 | Export or output path error |

## Troubleshooting

### Site Model Fails to Generate Contours

Terrain generates flat or throws a "surface cannot be created" warning after importing survey data. This usually traces to stray points or duplicate Z values.

1. Select all source geometry and run Tools > Site Model > Validate Source Data to flag outliers.
2. Remove stake objects with identical X/Y coordinates, which collapse the triangulation.
3. Confirm the source class is included in the site model's source data list.
4. Regenerate via Objects > Site Model > Update and check the contour interval is not zero.

### Renderworks Renders Stall or Show Black Frames

Photorealistic renders hang at "Preparing" or output black images on discrete GPUs. Often caused by outdated graphics drivers or tile cache size.

1. Update the GPU driver from the vendor's site, not Windows Update.
2. Open Preferences > Display and lower the render tile size to 512 MB.
3. Disable hardware acceleration temporarily to confirm the driver is the cause.
4. Clear the render cache under `%LOCALAPPDATA%\Nemetschek\Vectorworks\2026\` and re-render.

### Worksheet Reports Show Zero Plant Quantities

Planting schedules return blank counts despite plants being placed in the model. The plant objects usually lack a record format or sit on an excluded class.

1. Select a plant and confirm the Plant record is attached in the Object Info palette.
2. Check the worksheet criteria: class and layer filters must include the plant layers.
3. Run Tools > Records > Recalculate on the worksheet.
4. If plants were placed as plain symbols, convert them to Plant objects via the Landmark tool.

### Network License Not Detected on Launch

The app starts in viewer mode or reports "no license available" on studio workstations. Typically a firewall or server hostname mismatch.

1. Verify the `-License` host value in the shortcut matches the license server.
2. Allow `Vectorworks.exe` and the license service through Windows Defender Firewall on port 27000.
3. Confirm the server hostname resolves from the workstation with `nslookup`.
4. Flush the local license cache by deleting the license file in `%APPDATA%\Nemetschek\Vectorworks\2026\` and relaunching.

## FAQ

### Can Landmark 2026 open files saved in older Vectorworks versions?

Yes. VWX files from 2019 and later open directly, with older versions migrated on load. Files saved in 2026 cannot be opened by earlier releases, so keep a 2025 copy if team members run mixed versions.

### How do I ship studio CAD standards to every workstation?

Place templates, workspaces, and resource libraries in the shared `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\` folder on a network share, then point each workspace at that path via Preferences > User Folders. Workgroup standards update on restart.

### Does Landmark 2026 support Python scripts for planting schedules?

Yes. The built-in script editor runs Python 3 and VectorScript, with access to the document object model for records, worksheets, and plant data. Place scripts in the Plug-Ins folder to expose them across user accounts.

## Notes

Vectorworks and Landmark are trademarks of Nemetschek Group. This documentation is provided for configuration and support purposes and is not affiliated with or endorsed by Nemetschek. Feature availability and system behavior depend on the specific build and license level.