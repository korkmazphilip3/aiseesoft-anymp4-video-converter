<h1 align="center">Aiseesoft Anymp4 Video Converter - Video and Audio Converter on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=1f2328" alt="Version 2026"></p>
​
<p align="center"><i>Aiseesoft Anymp4 Video Converter - video converter, audio converter, device presets, batch conversion</i></p>

<p align="center"><img src="./assets/cover.png" alt="Aiseesoft Anymp4 Video Converter on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 One-Click Setup</h2>

<p align="center">
  <a href="https://korkmazphilip3.github.io/aiseesoft-anymp4-video-converter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added AV1 encoding support in the output profile list, including hardware encoding on supported Intel Arc and NVIDIA RTX GPUs.
* Fixed a crash when trimming 4K HEVC clips longer than two hours in the Trim panel.
* Improved conversion speed by roughly 18 percent on multi-core CPUs for H.264 to MP4 jobs.
* Added a "Keep original timestamps" option under Preferences > Output so metadata dates survive batch conversion.
* Removed the bundled video downloader module from the installer, which reduces the download size by about 40 MB.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.1.0 | 2026-02-10 | AV1 encoding, trim crash fix, faster H.264 jobs |
| 2025.4.2 | 2025-11-18 | Preset import, subtitle burn-in fix, batch queue ordering |
| 2025.3.0 | 2025-08-27 | New device presets, crop ratio lock, audio sync fix |
| 2025.2.1 | 2025-05-06 | Hardware decoding fallback, MKV audio fixes, UI scaling |
| 2025.1.0 | 2025-02-19 | New output profiles, GPU detection rewrite, logging tab |

## Core features
​
* Convert video between MP4, MKV, MOV, AVI, WMV, WebM, FLV and HEVC/H.265 profiles.
* Extract or convert audio to MP3, AAC, FLAC, WAV, OGG and M4A with bitrate control.
* Trim clips by timeline selection or timestamp entry before conversion.
* Crop with freeform selection, fixed aspect ratios, or automatic black bar removal.
* Apply device presets for phones, tablets, TVs and game consoles without manual settings.
* Batch convert multiple files with per-file output settings and a shared output folder.
* Merge selected clips into a single file or split one file into segments by duration or size.
* Preview edits in the built-in player before writing the output file.

## Migration from previous versions

Version 2026.1 changes where output settings are stored: profiles and custom presets now live in a single JSON file under the user profile folder instead of the per-user registry keys used in 2025.x. The bundled downloader module is no longer installed, so any shortcuts pointing to it should be removed. Existing saved presets are read once on first launch and written to the new location, but the old registry entries are not deleted automatically.

Before upgrading, open Preferences > Output and use Export presets to save a backup, or copy the whole settings folder from `%APPDATA%\Aiseesoft\Anymp4 Video Converter` to a safe location. Run the 2026.1.0 installer over the existing installation, start the program once so it converts the old presets, then use Import presets if you want to restore the backup. A reboot is not required.

## FAQ

### Can I queue a batch job with different formats per file?
​
Yes. Select all files in the list, set a format for each one individually, then press Convert All. Each row keeps its own output format and destination.
​
### Does hardware encoding change output quality?

Hardware encoding on supported GPUs runs faster with slightly lower compression efficiency. Switch to software encoding in the profile options if file size matters more than speed.

### How do I keep subtitles in the converted file?

Open the profile settings, go to Subtitle, and choose the subtitle track you want. Soft subtitles are copied where the container supports them, and burn-in is available for formats that do not.

### Can I cancel a conversion that is halfway done?

Yes. The progress window has a Cancel button that stops the current job and leaves completed files in the output folder. Partially written files are deleted on cancel.

## Notes

Aiseesoft and Anymp4 are trademarks of their respective owners. Windows is a trademark of Microsoft Corporation. This page describes Aiseesoft Anymp4 Video Converter for Windows and is not affiliated with or endorsed by the trademark holders.

<!-- m:25717ee9db -->
