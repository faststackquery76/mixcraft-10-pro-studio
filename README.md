<h1 align="center">Mixcraft 10 Pro Studio - loop-based recording and pitch editing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Mixcraft 10 Pro Studio - multitrack recording software, loop library, pitch correction, Windows DAW</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mixcraft 10 Pro Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Setup Button</h2>
​
<p align="center">
  <a href="https://faststackquery76.github.io/mixcraft-10-pro-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-clip pitch envelope editing to the Melodyne-style editor, with note split points selectable from the piano roll context menu.
* Fixed a crash when dragging loop-library files onto an armed track while the transport was recording.
* Improved audio engine threading so large sessions (80+ tracks) load and scrub faster on multicore Windows CPUs.
* Updated the bundled loop library index to refresh incrementally instead of rescanning the full collection on startup.
* Removed the legacy DirectX plug-in wrapper; VST3 and VST2 hosts remain unchanged.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 10.6.2 | 2026-02-18 | Clip pitch envelopes, loop index incremental refresh, recording drag-crash fix |
| 10.6.1 | 2026-01-27 | Audio engine threading, 80+ track scrub performance, VST3 scan fixes |
| 10.6.0 | 2025-12-09 | New pitch editor workflow, loop library metadata, DirectX wrapper deprecation |
| 10.5.4 | 2025-10-21 | MIDI controller mapping fix, metronome drift correction, mixer meter scaling |
| 10.5.3 | 2025-09-03 | WAV export bit depth options, ASIO buffer warning dialog, undo stack limit raised |

## Core features

* Arrange audio and MIDI clips on an unlimited-plus track timeline with loop-based dragging and snapping.
* Edit and quantize vocal pitch with the built-in Melodyne-style note and pitch curve editor.
* Browse thousands of bundled loops and sound kits from the in-app library with tempo and key filtering.
* Record multitrack audio through ASIO, WASAPI, or WaveRT drivers with input monitoring and punch recording.
* Sequence MIDI with the piano roll, step editor, and automation lanes for volume, pan, and plug-in parameters.
* Mix with per-track inserts, sends, buses, and a master chain hosting VST3 and VST2 plug-ins.
* Export stems, WAV, MP3, and OGG directly from the mixdown dialog with per-track render options.
* Undo history, project backups, and a portable project folder format for moving sessions between machines.

## Migration from previous versions

Mixcraft 10 Pro Studio changes the project file layout to store pitch envelope data per clip, so projects saved in version 10.6 and later will not open correctly in version 9 or earlier builds. The legacy DirectX plug-in wrapper has been removed, and any project relying on DirectX effects will list those inserts as missing until they are replaced with VST3 or VST2 equivalents. Settings now live under the Roaming AppData folder for the current Windows user rather than the previous shared application data location.
​
To upgrade, first back up your projects folder and export any custom loop or preset collections, then install the new build over the old one. Use the import option in Preferences to copy mixer templates, key bindings, and recent-project lists from the version 9 settings location; after that, open each project and recheck plug-in scans from the VST3 preference page.

## FAQ

### Does the pitch editor work on non-vocal audio?

Yes. The note detection runs on any monophonic audio clip, including bass, single-note guitar, and solo instruments, and you can adjust detection sensitivity per clip in the editor toolbar.

### Can I open projects saved in Mixcraft 9?

Projects open through a compatibility import that converts track layouts and automation. DirectX inserts are dropped, and clips with pitch data are flagged so you can review them before saving.

### Where are my recorded audio files stored?

Recordings go to the project folder you choose at session creation, or to a global recordings folder set in Preferences. Both paths are visible from the project settings dialog.

### Does Mixcraft 10 Pro Studio support third-party VST3 plug-ins?
​
Yes. VST3 and VST2 plug-ins are scanned from the plug-in management page in Preferences, and per-plug-in menus expose both generic and vendor parameter interfaces.

## Notes

Mixcraft and Acoustica are trademarks of Acoustica, Inc. Windows is a trademark of Microsoft Corporation. Plug-in format names and loop library credits belong to their respective owners. Feature availability and project compatibility can differ between builds, so confirm behavior against the release notes for your installed version.

<!-- m:f835d8e280 -->
