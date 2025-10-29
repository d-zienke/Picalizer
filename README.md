# Picalizer

**Pro-quality offline image converter** written in Rust.

> ⚠️ **Status:** Early development (MVP phase)

## Features

- **Implemented**
  - Input: HEIC/HEIF, JPEG, PNG, WebP
  - Output: JPEG (mozjpeg), PNG, WebP
  - Universal converter (auto-detect input format)
  - Simple GUI (Iced)
  - Examples: universal conversion, HEIC→JPEG

- **Planned (next)**
  - Batch processing and recursive folder scan
  - ICC color management (lcms2 integration across pipeline)
  - EXIF preservation and auto-rotation
  - High-quality resizing (Lanczos3, Catmull-Rom)
  - Preset system (TOML)
  - Production packaging and installers

## Quick Start

```bash
# Build GUI (recommended for first run)
cargo run --release -p picalizer-gui

# Run universal converter example (uses test_file.heic in repo root)
cargo run --release -p picalizer-core --example universal_converter

# Run a focused PoC (HEIC decode)
cargo run --release -p picalizer-core --example poc_heif_decode
```

### Linux prerequisites (build/runtime)

- Fedora:
  - Build: `sudo dnf install -y libheif-devel lcms2-devel`
  - Runtime HEIC plugin: `sudo dnf install -y rpmfusion-free-release` then `sudo dnf install -y libheif-freeworld`
- Debian/Ubuntu (approx.): `sudo apt install -y libheif-dev liblcms2-dev nasm`

### Windows build (.exe)

Follow the step-by-step guide:

- See docs/WINDOWS_SETUP.md

## Development

See [TODO.md](TODO.md) for the development roadmap.

### Repository structure

```text
picalizer/
├─ crates/
│  ├─ picalizer-core/      # decoding/encoding and converter
│  ├─ picalizer-cli/       # CLI scaffold (work in progress)
│  └─ picalizer-gui/       # Iced GUI
├─ examples/               # runnable examples
└─ docs/
   └─ WINDOWS_SETUP.md     # Windows build and packaging guide
```

## License

MIT License - see [LICENSE](LICENSE) file.

## Third-Party Libraries

See [THIRD_PARTY.md](THIRD_PARTY.md) for licenses of dependencies.
