<h1 align="center">Movavi Slideshow Maker 2025 - Photo to Video Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Movavi Slideshow Maker 2025 - slideshow editor, photo to video, transitions library, audio sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Movavi Slideshow Maker 2025 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Setup on Windows 10/11</h2>
​
<p align="center">
  <a href="https://high-repo-hub.github.io/movavi-slideshow-maker-2025/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added the Beat Sync tool to the Audio tab, which detects tempo in a loaded MP3 or WAV track and aligns slide cuts to the detected beats.
* Expanded the transitions library with 48 new entries across the Motion, Blur, and Light groups, all available in the Transitions browser.
* Improved preview rendering speed on multi-slide projects by caching decoded thumbnails, cutting full-preview redraw time roughly in half on 4K source photos.
* Fixed an export failure on MP4/H.264 when the .mov source clips carried rotated orientation metadata from a phone camera.
* Removed the legacy 4:3 NTSC export preset from the Save Video dialog; existing projects that referenced it fall back to MP4 16:9.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2025.3 | 2025-11-12 | Beat Sync, 48 new transitions, rotated video export fix |
| 2025.2.1 | 2025-09-30 | Slideshow wizard timing fix, PNG alpha compositing, faster preview cache |
| 2025.2 | 2025-08-19 | Audio ducking for music tracks, timeline zoom levels, JPEG export fix |
| 2025.1.2 | 2025-06-24 | HEIC import support, title editor font list, crash on empty audio track |
| 2025.1 | 2025-05-06 | Slideshow Maker 2025 launch, rebuilt timeline, 12 new title styles |

## Core features
​
* Assemble slideshows from JPG, PNG, HEIC, BMP, and TIFF photos with drag-and-drop ordering on the timeline.
* Apply transitions from a library grouped into Motion, Blur, Light, and Classic sets, with per-transition duration control.
* Sync slide changes to audio using the Beat Sync tool on any imported MP3, WAV, or AAC track.
* Add titles and text callouts from the built-in title styles, with font, size, and animation settings in the Titles panel.
* Layer background music with automatic ducking under video-audio segments and adjust volume per track with fade in and fade out.
* Export to MP4, MOV, AVI, WMV, and MKV with H.264 or H.265 video and AAC audio, at preset or custom resolutions up to 4K.
* Save work as .mvm project files that keep source photo references, timeline positions, and audio links.

## Migration from previous versions

Projects saved in Movavi Slideshow Maker 2024 open in 2025 and keep their timeline arrangement, transitions, and titles. The 4:3 NTSC export preset is gone, so projects that used it will report a missing preset and need a different export format chosen. Settings moved from the program folder to %APPDATA%\Movavi\SlideshowMaker2025, and favorites in the Transitions browser are stored in the new location.

Before upgrading on Windows, open the 2024 version and use File > Export Project Archive on any project you need to keep, which bundles source photos with the project. Install 2025 over the existing folder, launch it once, then use Settings > Import Preferences From Previous Version to copy saved export presets and transition favorites. Keep the 2024 install until the first 2025 export completes successfully.

## FAQ

### Do my 2024 projects open without changes in 2025?

Opening them works and the timeline is preserved. The only break is the removed 4:3 NTSC export preset, which prompts you to select another export format before saving video.

### Does Beat Sync work with music that has a variable tempo?

Beat Sync assumes a steady tempo and positions cuts against the average beat interval. Tracks that speed up or slow down should be cut manually on the timeline.

### Where are transition favorites stored now?

Favorites live in %APPDATA%\Movavi\SlideshowMaker2025\favorites.json. Copy that file to a new machine to carry them across, or use Settings > Import Preferences From Previous Version.

### Can I export a slideshow as individual frames instead of a video?

Yes. Choose Save Video and pick the PNG or JPEG image sequence option, which writes one file per slide into the selected output folder.

## Notes

Movavi and Slideshow Maker are trademarks of Movavi Software Limited. Windows is a trademark of Microsoft Corporation. Version numbers, dates, and feature details listed here reflect the 2025 release line and may differ in regional builds.

<!-- m:c4612ce3b4 -->
