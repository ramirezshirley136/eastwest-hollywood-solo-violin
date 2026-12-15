<h1 align="center">Eastwest Hollywood Solo Violin - Solo Violin Sample Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Eastwest Hollywood Solo Violin - solo violin sample library, film scoring, TV composition, articulation sets, legato patches</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eastwest Hollywood Solo Violin on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🔧 Run the Setup</h2>

<p align="center">
  <a href="https://ramirezshirley136.github.io/eastwest-hollywood-solo-violin/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added extended legato intervals so slurred transitions now cover fourths through octaves without re-bowing artifacts.
* Fixed a bug where the Vibrato Depth controller reset to zero after switching articulations in the Articulation Manager.
* Improved streaming performance for the 24-bit sample pool, lowering initial load time on the Keyswitch page by roughly 15 percent.
* Removed the legacy 16-bit patch set from the factory folder; 24-bit patches are now the only default load.
* Updated the bundled Eastwest Installation Center to version 3.4.2 with faster library verification on Windows.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Extended legato intervals, Articulation Manager fix, faster load |
| 2026.1 | 2026-01-20 | New marcato shorts, keyswitch editor, Windows 11 audio fix |
| 2025.5 | 2025-11-14 | Repaired tuning drift, added con sordino patch, installer update |
| 2025.4 | 2025-09-03 | Rebalanced dynamics layers, faster sample purging |
| 2025.3 | 2025-07-22 | Added sul tasto articulation, fixed legato release tails |

## Core features

* Captures solo violin articulations including legato, marcato, staccato, spiccato, tremolo, and pizzicato.
* Keyswitch and articulation switching driven from the Articulation Manager inside the player.
* Round robin and dynamic layers recorded across the solo violin's full range.
* Legato intervals with adjustable portamento and vibrato depth controls.
* Con sordino and sul tasto patches for muted and coloristic scoring passes.
* Sample streaming tuned for 24-bit libraries on Windows 10 and 11.
* Time-aligned shorts and release tails for consistent rhythm section timing.
* Factory presets organized by scoring role, from exposed melody to section blend.

## Migration from previous versions

Version 2026.2 drops the 16-bit patch set and moves all articulation mappings into the single Articulation Manager, so any custom keyswitch layouts saved under 2025.x will not load as-is. Settings previously stored per-patch now live in one library-level preset file, and the old per-patch folders are ignored.

Before upgrading, export your custom articulation layouts from the previous player and copy your library preset folder to a backup location outside the install directory on Windows. After installing 2026.2, reopen the Articulation Manager, import the exported layouts, and confirm your controller assignments before saving the library preset again.

## FAQ
​
### Does the vibrato depth control apply to every articulation?

It applies to the sustained and legato patches. Shorts use fixed recorded vibrato, so the controller is ignored on staccato and spiccato.

### Can I load the con sordino and sul tasto patches at the same time?

Yes. Both load as separate instruments in the player, and you can layer them in the same instance or split them across two instances.

### Which sample rate are the 2026.2 patches recorded at?

The factory patches ship at 24-bit with 44.1 kHz and 48 kHz versions available in the installer.

### Do custom keyswitch layouts carry over from 2025.x?

Not automatically. Export them from the previous player and import them through the Articulation Manager after upgrading.

## Notes

Eastwest Hollywood Solo Violin is a product of Eastwest Sounds. Windows is a trademark of Microsoft Corporation. All other trademarks are the property of their respective owners. Product features and sample content may change between releases.

<!-- m:0cd9cd0450 -->

