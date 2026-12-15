<h1 align="center">Red Giant Keying Suite - Chroma Key and Matte Tools on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Red Giant Keying Suite - chroma key plugins, spill suppression, matte extraction, edge refinement</i></p>

<p align="center"><img src="./assets/cover.png" alt="Red Giant Keying Suite on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup Button</h2>

<p align="center">
  <a href="https://east-app-light.github.io/red-giant-keying-suite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Matte Refine panel with per-channel edge contraction and feather controls for hair and motion-blur detail.
* Fixed spill suppression shifting skin tones toward magenta on green screens lit with mixed LED and tungsten sources.
* Improved Render Queue throughput on 4K and 6K comps by caching keyed alpha between frames during preview.
* Removed the legacy Key Correct plug-in from the installer; existing projects load it through the compatibility shim.
* Updated the bundled OFX host bridge to resolve keying results matching the host color pipeline on multi-monitor setups.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Matte Refine panel, spill fix, faster 4K preview |
| 2026.1 | 2026-01-14 | Edge feathering controls, OFX bridge update |
| 2025.4 | 2025-11-06 | Alpha caching, tracker stability fixes |
| 2025.3 | 2025-09-23 | Mask cleanup tools, blue screen spill tuning |
| 2025.2 | 2025-08-05 | Native preset browser, render queue fixes |

## Core features

* Keys green, blue, and mixed backgrounds with adjustable tolerance, softness, and gain.
* Suppresses background spill while preserving foreground color across skin and fabric.
* Extracts and refines mattes with edge shrink, blur, and per-channel correction controls.
* Cleans up key noise and isolated holes using masked cleanup and garbage matte tools.
* Preserves semi-transparent edges for hair, glass, smoke, and motion-blurred subjects.
* Exposes every keying parameter to host keyframe animation and expression controls.
* Ships as OFX plug-ins that load directly into supported Windows compositing hosts.
* Includes a preset browser with saved key and refine setups per project.

## Migration from previous versions

Version 2026.2 keeps the 2025.x project format readable and converts settings on first load, so existing comps open without manual rework. The main change is the removal of the standalone Key Correct plug-in, which is now folded into the Keying Suite panel and handled by a compatibility shim for older projects. Custom Key Correct presets stored in the old user presets folder are not read by the shim and must be recreated in the new preset browser.

Before upgrading, open your host and back up the Red Giant preset folder under your Windows user profile, then export any project-level keying presets you want to keep. Run the 2026.2 installer over the existing installation, restart the compositing host, and open a project that uses the old Key Correct effects to confirm the shim loads them. If a preset is missing, rebuild it once in the new Matte Refine panel and save it to the preset browser.
​
## FAQ

### Does the Matte Refine panel work inside the Freeform host?

Yes. The panel appears as standard parameter groups on every OFX host listed in the plug-in manifest, including Freeform, and all its controls keyframe normally.

### Can I keep keying blue screen footage and green screen footage in one project?

Yes. Each instance stores its own background color, tolerance, and spill settings, so green and blue shots can share a comp without switching presets.

### Where are the plug-ins stored after the 2026.2 update?

They install to the standard Red Giant plug-in directory and the 32-bit legacy folder is no longer created. The bundle manager lists the exact path under the plug-in details panel.
​
### What happens to my old Key Correct presets?
​
They stay on disk but are not imported. Rebuild them once in the new panel and save them to the preset browser, after which they load for every project.

## Notes

Red Giant and Keying Suite are trademarks of Maxon Computer GmbH. This page is independent documentation for the Windows plugin bundle and is not endorsed by the vendor. Host application names belong to their respective owners.

<!-- m:11baeda514 -->
