<h1 align="center">Avid Pro Tools Artist - Audio Recording and Mixing DAW for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Avid Pro Tools Artist - DAW software, audio recording, MIDI editing, plugin suite</i></p>

<p align="center"><img src="./assets/cover.png" alt="Avid Pro Tools Artist on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Open the Setup Guide</h2>

<p align="center">
  <a href="https://kernelowlold.github.io/avid-pro-tools-artist/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added native MIDI Learn mapping for third-party instrument plugins in the MIDI Editor window, including import of controller maps from `.ptmap` files.
* Fixed a session crash that occurred when consolidating clips with fades longer than four seconds on AAF import.
* Improved disk cache performance during multitrack tracking, reducing playback dropouts with 64 active audio tracks and Elastic Audio enabled.
* Changed the Playback Engine dialog to remember the last selected buffer size per audio device instead of resetting to 256 samples.
* Removed the legacy 32-bit ReWire bridge, so ReWire-capable plugins now load only through the 64-bit AAX wrapper.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | MIDI Learn mapping, AAF consolidator fix, disk cache tuning |
| 2026.1 | 2026-01-22 | Per-device buffer memory, new clip effects, loop recorder fix |
| 2025.10 | 2025-10-15 | Bundled plugin updates, mix window routing fix, latency compensation |
| 2025.9 | 2025-09-09 | Startup time improvement, MIDI Editor grid snap, I/O import fix |
| 2025.6 | 2025-06-03 | .paf session format support, sidebar search, metering fix |

## Core features

* Records and edits audio on up to 64 audio tracks per session, with clip gain, fades and audiosuite processing.
* Provides MIDI editing tools for notes, controllers and velocity, plus step input and quantize.
* Ships with a bundled plugin suite covering EQ, dynamics, reverb and processing.
* Supports recording, editing and mixing with the Mix and Edit window routing workflow.
* Handles multiple session file formats, including `.ptx`, `.paf` and `.aaf` interchange.
* Includes metering, latency compensation and low-latency monitoring through the Playback Engine.
* Keeps a saved list of recent sessions and supports per-session window layouts.

## Migration from previous versions
​
The previous major version stored ReWire bridge settings under a legacy 32-bit key in the Windows registry, and those entries are no longer read in this release. Session files open without conversion, but any ReWire-dependent plugin routing must be reassigned, and the plugin suite now resolves only 64-bit AAX installs. Buffer size preferences from earlier versions are not carried over and are applied per audio device instead.

To upgrade, run the installer, then in Windows back up your session folders along with `%LOCALAPPDATA%\Avid\Pro Tools` and the `%APPDATA%\Avid` folder before installing. After first launch, use File, Import, and the Utilities folder to bring over your old I/O setup and session templates through the import options dialog.

## FAQ

### Can Pro Tools Artist sessions open in Pro Tools Studio or Ultimate?

Sessions saved in Artist open in Studio and Ultimate without conversion. The reverse works only when the session stays within the 64 audio track limit; sessions with more tracks report an error.

### How many audio tracks can I use in a single session?

You can have 64 active audio tracks at a time, with additional inactive tracks held in the session for routing and organization. MIDI tracks and instrument tracks are counted separately from the audio track ceiling.

### Which plugin formats does the bundled suite use?

The bundled suite installs as 64-bit AAX plugins. ReWire wrappers and legacy RTAS plugins are no longer loaded, so older third-party RTAS installs have to be reinstalled as AAX.
​
### Where are my I/O setups and session templates stored?

I/O setups live under `%APPDATA%\Avid\Pro Tools\IO Settings` and templates under the same Avid folder in `Session Templates`. Both can be exported and imported from the File menu so you can reuse them across machines.

## Notes

Pro Tools, Avid and the Avid logo are trademarks of Avid Technology, Inc. Windows is a trademark of Microsoft Corporation. All other product names, plugin names and session format references belong to their respective owners.

<!-- m:c2196ec42b -->

