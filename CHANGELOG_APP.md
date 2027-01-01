# VTracer App Changelog

All notable changes to the VTracer desktop app will be documented in this file.

## 1.1.0 - Build 329 - 2026-12-31

### Changed (Gen AI)

* OpenAI Codex rounds keep their transparent background through to the trace, so a white subject no longer loses parts of itself to the background. Needs engine 2.1.1 or later.

### Fixed (Gen AI)

* A finished round could show up very small in the corner of the canvas. Re-trace an affected round to correct it.
* A transparent image used as a reference no longer gets a black background.

## 1.1.0 - Build 324 - 2026-12-25

### Added

* VTracer 1 Line Art mode: traces a black-and-white drawing into centerline strokes of constant width. Needs B/W clustering.
* New line art samples: Line Art in VTracer 1, and Bird Ink in VTracer 2 (needs engine 2.1 or later).
* Help > Knowledge base opens the VTracer guides at vtracer.app/kb.

### Fixed (Gen AI)

* On Apple silicon, the local model runtime installs on macOS 15 again. It wrongly asked for macOS 26.

## 1.0.0 - Build 319 - 2026-12-23

### Added

* Open in Stylus: sends the traced artwork to the Stylus desktop app as a new project.
* Right-click a shape on the canvas to copy it as SVG.

### Added (Gen AI)

* Right-click a finished round on the canvas to use it as a reference image.
* Right-click the sketch preview to copy the image.

### Changed (Gen AI)

* FLUX.2 klein 9B now uses a Q8 text encoder, and needs about 19-20 GB of memory. Updating an installed copy downloads only the files that changed.

## 1.0.0 - Build 314 - 2026-12-10

### Added (Gen AI)

* Added FLUX.2 klein 9B (distilled, Q8) to the model catalog. Non-commercial use only.

### Changed (Gen AI)

* Hovering a greyed Generate button says why it's disabled in tooltip.

## 1.0.0 - Build 307 - 2026-12-08

### Added

* VTracer 2 Line Art traces SVG and XSVG files: open or drop one, and pick its ink with Ink Color and Ink Tolerance. Needs engine 2.1.1 or later.
* VTracer 2 Line Art: Path Precision. Needs engine 2.1.1 or later.

### Changed

* The Account page lists only active activations by default; "Show inactive" lists the rest. Any active device's seat can be released.
* The sketch mode Reimagine is now called Redraw.

### Fixed (Gen AI)

* An OpenAI Codex round from the original image no longer describes it to Codex as a pencil sketch.

## 1.0.0 - Build 290 - 2026-12-01

### Changed

* VTracer 2 Line Art: moving the threshold previews the binarized image on the canvas.

## 1.0.0 - Build 286 - 2026-11-30

### Added

* VTracer 2 Ultra resolution, a finer model for detailed illustrations. Needs engine 2.1 or later and a compatible GPU, runs 2x slower than Fine.
* VTracer 2 Line Art mode: traces black-and-white drawings into strokes of varying width, also known as "centerline trace" or "skeletal trace". Needs engine 2.1 or later.
* VTracer 2 Color Fitting: trace to at most a number of colors, or to a fixed palette, as in VTracer 1. Needs engine 2.1 or later.

### Changed

* VTracer 1 color fitting algorithm.

### Fixed

* (Linux) Updates install on Fedora: the .rpm is now signed.

### Added (Gen AI)

* A Runtime tab to install and switch between stable-diffusion.cpp builds.

## 1.0.0-alpha.4 - Build 273 - 2026-11-21

### Added

* (Linux) The AppImage is no longer offered. Arch Linux and Manjaro users please download the Arch package from the release, unpack it, and run `makepkg -si`.

### Fixed

* (Linux) Signing in works when the login keyring was still locked when VTracer started.

### Added (Gen AI)

* A sketch round can start from extracted ink (B/W), shaded (Color), or the original.

## 1.0.0-alpha.4 - Build 267 - 2026-11-20

### Changed

* Upgraded XSVG to 0.3

## 1.0.0-alpha.4 - Build 266 - 2026-11-17

### Changed

* Save as XSVG writes an artboard with both background and foreground layers.
* Saving a very large trace with Remove Background on is much faster.

### Fixed

* The Account page now updates its license and devices when a trial renewal completes.

### Fixed (Gen AI)

* An OpenAI Codex round no longer fails with "provider produced no output" when Codex could not copy the generated image.

## 1.0.0-alpha.4 - Build 263 - 2026-11-12

* Small UI improvements

## 1.0.0-alpha.4 - Build 261 - 2026-11-11

### Fixed

* VTracer 2 now shows Rendering while a very large image (over 16 megapixels) is traced, instead of looking stalled.
* (Windows) Installing a VTracer engine no longer fails when antivirus software is scanning the download.

## 1.0.0-alpha.4 - Build 257 - 2026-11-10

### Changed

* (Linux) The package is now named `vtracer`, and replaces the old `v-tracer` package on update.

### Fixed

* A long error message can be expanded with "More", and its text can be selected and copied.

### Fixed (Gen AI)

* (Windows/Linux) A round that runs out of GPU memory is retried with the model in system memory, instead of failing.

## 1.0.0-alpha.4 - Build 253 - 2026-11-09

### Added

* Settings > Tracing > VTracer 2 Engine: "Use GPU acceleration where available". Turn it off to run the engine on CPU only.
* (Linux) Gen AI local models can now be installed. Requires Vulkan support.

## 1.0.0-alpha.4 - Build 247 - 2026-11-08

### Added

* (Linux) VTracer 2 now runs on Linux x86_64, shipped as .deb and .rpm. (.appimage does not support VTracer 2 yet)
* Help > Diagnostics, to copy into a support request.

### Fixed

* Paste an image into the Gen AI tab.
* (Linux) Undo, Redo and the Edit menu, and pasting images with Ctrl+V.
* An activation on an ended trial now shows as Expired.

## 1.0.0-alpha.4 - Build 238 - 2026-10-12

### Fixed

* Confirm before delete generation and trace history.

### Added (Gen AI)

* Use another round's generated output as reference image. Pick "Use as reference image" from a round's 3 dot menu.

## 1.0.0-alpha.4 - Build 235 - 2026-10-12

### Fixed

* Allow installing older VTracer engine versions.
* (macOS) VT2 runs CPU fallback on Metal failure.

## 1.0.0-alpha.4 - Build 225 - 2026-10-09

### Added

* 日本語 for UI display language.
* Mesh Gradient option, for smooth shading.
* Save as [XSVG](https://xsvg.visioncortex.org/), from the dropdown below Save as SVG.

### Added (Gen AI)

* Prompts written in Chinese, Japanese or Korean are translated to English on your machine for models that only read English. The translation model can be downloaded from the Language tab.
* Art style names and model notes are shown in the app's language.
* Mesh Gradient option in Tracing options.

### Fixed (Gen AI)

* A starred round can no longer be deleted.
* Better stray decoration removal.

## 1.0.0-alpha.4 - Build 208 - 2026-10-02

### Added

* Fact sheet now translated to Chinese

### Added (Gen AI)

* Added reference image mode for FLUX 2

## 1.0.0-alpha.4 - Build 201 - 2026-09-29

### Added

* Support sign in with Microsoft account

## 1.0.0-alpha.4 - Build 197 - 2026-09-28

### Added

* Renew trial license in app by submitting feature request or testimonial.

### Added (Gen AI)

* Support Z-Image model family.

### Fixed

* Reinstall on same machine now replaces a seat instead of error.

## 1.0.0-alpha.4 - Build 188 - 2026-09-28

### Added (Gen AI)

* Support image-to-image generation. You can now provide a pencil sketch together with a prompt.

## 1.0.0-alpha.4 - Build 180 - 2026-09-19

### Added

* Help > Give Feedback. Report an issue, ask for a feature, or give us testimonial. We welcome your feedback.

### Fixed (Gen AI)

* All eight art styles now work with OpenAI Codex.
* The art style picker was missing from the prompt panel.
* Highlighting the wrong round as running.
* Switching to the tab now restores the correct model and art style.

## 1.0.0-alpha.4 - Build 173 - 2026-09-17

### Added (Gen AI)

* Now supports graphic generation using OpenAI Codex. You have to authenticate Codex yourself, and it consumes token from your plan. The prompt will be sent to OpenAI

## 1.0.0-alpha.4 - Build 166 - 2026-09-16

### Added

* VTracer 2 now picks the optimal Gradient Step on first trace

### Fixed

* Remove Background stayed on but stopped showing on the canvas after switching tabs.

## 1.0.0-alpha.4 - Build 161 - 2026-09-12

### Added

* 简体中文 for UI display language.

### Added (Gen AI)

* Generation on your own sd-server
* Inked, an art style for SDXL-Turbo

## 1.0.0-alpha.4 - Build 151 - 2026-09-09

### Added

* An model manager to install/uninstall VTracer 2 engine versions
* Factory Reset under Settings > Application. It removes everything VTracer 2 and Gen AI keep on the device

### Fixed

* Trial activation issues

## 1.0.0-alpha.4 - Build 143 - 2026-09-08

### Added (Gen AI)

* The FLUX model family, alongside the Stable Diffusion models
* Art styles for the FLUX models
* Starring a round in the left panel, each round also shows the model
* Gradient Step is now determined dynamically, picking the optimal value per artwork

## 1.0.0-alpha.4 - Build 133 - 2026-09-07

### Added

* Gen AI preview. Supports 2 Stable Diffusion model lines, SD Turbo and SDXL Turbo. Requires Vulkan support on Windows. Requires an active VT2 license.
* The app now offer VTracer 2 engine update.

### Changed

* VTracer 2 composites with Stacked rather than Cutout by default.
* An expired VTracer 2 trial no longer locks the images you have already traced. They can still be reopened and exported, and only new tracing needs an active licence.

### Fixed

* Retrying VTracer 2 setup after an interrupted install no longer asks for a second device seat for the same machine.
* A trace with its background removed now sits on a light checkerboard in dark mode.

## 1.0.0-alpha.4 - Build 116 - 2026-08-29

### Added

* VTracer 2 preview. Trial license can be activated in app.
* SVG saving without a dialog. A preferred save folder can be set in Preferences, or the app can keep asking each time.
* A source image display preference, choosing smooth or pixelated scaling for the source image.
* Selected SVG shapes now show their bounds, and can be dragged around the canvas to inspect what sits beneath them.
* A configurable disk cache limit for VTracer 2, defaulting to 2 GB. Lowering it reclaims space immediately.

### Fixed

* Pasting an image now works consistently across the app rather than only when the canvas held focus.

## 1.0.0-alpha.3 - Build 59 - 2026-08-14

### Added

* User-managed presets. A preset stores the complete tracing configuration and its source image; presets can be created or updated by name, reordered, deleted, and restored to the shipped defaults.
* Side-by-side comparison mode with synchronized, mirrored views of the source image and generated SVG. Switching between overlay and side-by-side comparison preserves the canvas position and zoom.
* A new etched-cat sample demonstrating adaptive black-and-white tracing.

### Changed

* The canvas comparator and SVG rendering now remain sharp and stable while zooming, panning, dragging the divider, and switching comparison modes.

### Fixed

* Trace sessions recover after an engine panic instead of leaving the app stuck with an unavailable session cache.
* Large images and repeated image uploads no longer leave the frontend unable to start a new trace.

## 1.0.0-alpha.3 - 2026-08-01

First public preview of the rebuilt VTracer desktop app.

### Added

* Native VTracer 1.0 tracing for macOS and Windows, with Linux packaging support.
* Cancellable tracing with stage-aware progress. Changing a tracing control aborts obsolete work and immediately starts the new trace.
* Session caching that reuses expensive clustering work while tuning compatible curve and color fitting settings.
* An interactive source/SVG comparator with a draggable divider, zoom controls, scroll-to-zoom, drag-to-pan, actual-size and fit modes, and a focused full-canvas view.
* SVG shape inspection with yellow hover outlines and selectable curve nodes.
* Full controls for color, black-and-white, and watershed clustering; stacked and seam-free cutout composition; pixel, polygon, and spline fitting; fixed palettes; adaptive thresholding; and curve simplification.
* Open, paste, and drag-and-drop image input, including EXIF orientation normalization for camera images.
* A scrollable sample preset strip with image credits.
* Native SVG save dialogs and save completion feedback.
* System light and dark themes.
* In-app update checks, engine release notes, and open-source license information.

### Changed

* Tracing runs in the native backend rather than WebAssembly.
* The desktop shell serves the frontend and API over an authenticated loopback HTTP session, aligning development and production behavior.

### Fixed

* External links open directly in the default browser on macOS and Windows without displaying a command window.
* Native context menus are suppressed across production app surfaces.
