# VTracer 2 Changelog

All notable changes to the VTracer 2 engine will be documented in this file.

## 2.1.2 - 2026-12-15

* Handle transparent PNGs.

## 2.1.1 - 2026-12-08

* Line Art model curve fitter improvements with path precision.
* Line Art model now support retracing SVGs.
* Graphic model performance improvements on images output by diffusion models.
* Graphic model improvements on background removal.

## 2.1.0 - 2026-11-30

* Line Art model. Traces black-and-white drawings into centerline strokes, also known as "centerline trace" or "skeletal trace". Strokes have a constant width in SVG and a varying width in XSVG.
    - Line Art traces solid areas as filled shapes, and keeps them in their own layer in XSVG.
* Ultra resolution, a finer model for detailed illustrations. Needs a compatible GPU, runs 2x slower than Fine.
* Color Fitting. Trace to at most a number of colors, or to a fixed palette.
* Upgrade XSVG to 0.3.1 with variable-width strokes.

## 2.0.15 - 2026-11-21

* Upgrade XSVG to 0.3.0 with optimized mesh gradient output. Mesh PNGs are now compressed.
* Now support Arch Linux.

## 2.0.14 - 2026-11-11

* Support vulkan on Windows for GPU acceleration.
* Engine performance improvement. Now uses 50% less memory and runs up to 2x faster on integrated GPUs.

## 2.0.12 - 2026-11-09

* Support vulkan on Linux for GPU acceleration. If you run into errors, please uncheck "Use GPU acceleration" under Settings > Tracing.

## 2.0.11 - 2026-11-08

* Support running on Linux.
* Better multi-threaded processing (runs faster) on CPU.

## 2.0.10 - 2026-10-16

* Fixed Metal issue on macOS.

## 2.0.9 - 2026-10-09

* Tracing quality improvement. Improved ink fragment merging. Better mesh gradient output.

## 2.0.8 - 2026-10-02

* Pencil sketch model improvement. Removes grid and rules better. Also better color blobs.

## 2.0.6 - 2026-09-24

Requires Build 181+ onwards

* Pencil sketch clean up model
* Tracing quality improvement on background separation

## 2.0.5 - 2026-09-20

* Tracing quality improvement. Traces inked graphics better

## 2.0.4 - 2026-09-07

* Tracing quality improvement. Traces small circles better
* Gradient step now allow app to pick optimal value

## 2.0.3 - 2026-08-29

Initial release. Supported systems:

* macOS on Apple Silicon
* Windows 10 x64 with TPM, Windows 11