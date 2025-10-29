# Picalizer — Plan rozwoju projektu

> **Status:** Projekt w fazie planowania
> **Ostatnia aktualizacja:** 2025-10-29

---

## 📋 Spis treści

1. [Zmiany w stacku technicznym](#zmiany-w-stacku-technicznym)
2. [Struktura projektu](#struktura-projektu)
3. [Faza 0: Fundament](#faza-0-fundament)
4. [Faza 1: MVP CLI](#faza-1-mvp-cli)
5. [Faza 2: GUI](#faza-2-gui)
6. [Faza 3: Rozszerzenia i jakość](#faza-3-rozszerzenia-i-jakość)
7. [Dependency Management](#dependency-management)
8. [Kryteria jakości](#kryteria-jakości)
9. [Infrastruktura CI/CD](#infrastruktura-cicd)

---

## 🔧 Zmiany w stacku technicznym

Po researchu technologicznym proponuję następujące zmiany względem `concept.md`:

### ✅ Zatwierdzone technologie

| Kategoria | Biblioteka | Uzasadnienie |
|-----------|-----------|--------------|
| **Resize** | `fast_image_resize` | Pure Rust, SIMD-optimized, szybszy niż libvips, łatwiejszy bundling |
| **AVIF encoding** | `ravif` (rav1e) | Pure Rust, doskonała jakość, aktywnie rozwijany |
| **EXIF** | `kamadak-exif` | Pure Rust, wystarczająca funkcjonalność dla MVP |
| **JPEG decode** | `image` crate | Stabilny, dobry dla czytania, mozjpeg tylko do zapisu |
| **Color management** | `lcms2` | Sprawdzone bindingi, stabilne API |
| **HEIC/HEIF** | `libheif-rs` | Najlepsze dostępne bindingi (v1.17-1.20) |
| **WebP** | `libwebp-sys` + `webp` | Oficjalne bindingi, pełna funkcjonalność |
| **JPEG encode** | `mozjpeg` | Najlepsza jakość kompresji JPEG |
| **GUI** | `iced` (v0.12+) | Stabilny, używany w COSMIC, MIT, dobra dokumentacja |

### 🎯 Przewaga Pure Rust

Priorytet na craty pure Rust gdzie możliwe:

- **Łatwiejszy cross-compilation**
- **Prostszy bundling dla Windows**
- **Mniejsze ryzyko bezpieczeństwa**
- **Lepsze error handling**

### ⚠️ Zależności C (niezbędne minimum)

- `libheif` (HEIC/HEIF dekoder - brak alternatywy)
- `lcms2` (color management - najlepsze dostępne)
- `mozjpeg` (jakość zapisu JPEG)
- `libwebp` (WebP encoding/decoding)

---

## 📁 Struktura projektu

```
picalizer/
├── .github/
│   └── workflows/
│       ├── ci.yml              # CI/CD pipeline
│       ├── release.yml         # Automated releases
│       └── security.yml        # Dependency scanning
├── .gitignore
├── LICENSE                     # MIT
├── README.md                   # Główna dokumentacja
├── THIRD_PARTY.md             # Licencje bibliotek
├── Cargo.toml                 # Workspace root
├── Cargo.lock                 # Locked dependencies
├── concept.md                 # Oryginalna koncepcja
├── TODO.md                    # Ten plik
├── docs/
│   ├── architecture.md        # Architektura systemu
│   ├── color-management.md    # Dokumentacja ICC/color
│   ├── api.md                 # API reference
│   └── benchmarks.md          # Wyniki benchmarków
├── crates/
│   ├── picalizer-core/        # Główna logika
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── config.rs      # ConvertOptions, presets
│   │   │   ├── pipeline.rs    # Main conversion pipeline
│   │   │   ├── decode/        # Dekoders
│   │   │   │   ├── mod.rs
│   │   │   │   ├── heif.rs
│   │   │   │   ├── jpeg.rs
│   │   │   │   ├── png.rs
│   │   │   │   └── webp.rs
│   │   │   ├── encode/        # Encoders
│   │   │   │   ├── mod.rs
│   │   │   │   ├── jpeg.rs    # mozjpeg
│   │   │   │   ├── png.rs
│   │   │   │   ├── webp.rs
│   │   │   │   └── avif.rs    # ravif
│   │   │   ├── color/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── icc.rs     # lcms2 wrapper
│   │   │   │   └── gamma.rs   # sRGB/linear conversions
│   │   │   ├── resize/
│   │   │   │   ├── mod.rs
│   │   │   │   └── filters.rs # Lanczos, Catmull-Rom
│   │   │   ├── exif/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── copy.rs    # EXIF copying
│   │   │   │   └── orientation.rs
│   │   │   ├── metadata/
│   │   │   │   ├── mod.rs
│   │   │   │   └── probe.rs   # Image info extraction
│   │   │   ├── jobs/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── queue.rs   # Job queue
│   │   │   │   └── worker.rs  # Thread pool
│   │   │   ├── fs/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── walker.rs  # Directory scanning
│   │   │   │   └── naming.rs  # File naming templates
│   │   │   ├── preset/
│   │   │   │   ├── mod.rs
│   │   │   │   └── toml.rs    # Preset serialization
│   │   │   ├── logging/
│   │   │   │   ├── mod.rs
│   │   │   │   └── ndjson.rs  # NDJSON logger
│   │   │   └── error.rs       # Error types
│   │   ├── tests/
│   │   │   ├── integration.rs
│   │   │   ├── quality.rs     # Quality tests
│   │   │   └── fixtures/      # Test images
│   │   └── benches/
│   │       └── pipeline.rs
│   ├── picalizer-cli/         # CLI interface
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── commands/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── convert.rs
│   │   │   │   ├── probe.rs
│   │   │   │   └── preset.rs
│   │   │   └── args.rs        # Clap arguments
│   │   └── tests/
│   │       └── cli.rs
│   └── picalizer-gui/         # GUI (Iced)
│       ├── Cargo.toml
│       ├── src/
│       │   ├── main.rs
│       │   ├── app.rs         # Main app state
│       │   ├── theme.rs       # Dark theme
│       │   ├── widgets/
│       │   │   ├── mod.rs
│       │   │   ├── file_drop.rs
│       │   │   ├── quality_slider.rs
│       │   │   └── progress.rs
│       │   └── views/
│       │       ├── mod.rs
│       │       ├── main.rs
│       │       ├── settings.rs
│       │       └── queue.rs
│       └── assets/
│           └── icon.png
├── scripts/
│   ├── bundle-windows.sh      # Windows bundling
│   ├── bundle-linux.sh        # AppImage creation
│   └── test-quality.sh        # Quality regression tests
└── dist/                      # Build artifacts (gitignored)
    ├── windows/
    └── linux/
```

---

## 🏗️ Faza 0: Fundament

**Cel:** Przygotować workspace i podstawowe narzędzia

### 0.1 Setup projektu

- [ ] Inicjalizacja Cargo workspace

  ```toml
  [workspace]
  members = ["crates/picalizer-core", "crates/picalizer-cli", "crates/picalizer-gui"]
  resolver = "2"
  ```

- [ ] Konfiguracja `.gitignore`
- [ ] Utworzenie `LICENSE` (MIT)
- [ ] Podstawowy `README.md` z opisem projektu
- [ ] Setup `rustfmt.toml` i `clippy.toml`

### 0.2 Dependency research & testing

- [ ] **Test `libheif-rs`**: Weryfikacja dekodowania HEIC na Windows i Linux
- [ ] **Test `fast_image_resize`**: Benchmark różnych filtrów (Lanczos3, Catmull-Rom)
- [ ] **Test `lcms2`**: ICC profile conversion (sRGB, Display P3)
- [ ] **Test `mozjpeg`**: Quality mapping, subsampling (4:4:4, 4:2:0)
- [ ] **Test `ravif`**: AVIF encoding quality vs speed trade-offs
- [ ] **Test `kamadak-exif`**: EXIF copying, Orientation handling

**Deliverable:** Proof-of-concept (`examples/poc_*.rs`) dla każdej głównej biblioteki

### 0.3 Error handling strategy

- [ ] Zdefiniowanie `PicalizerError` enum
- [ ] Integracja z `thiserror`
- [ ] Error codes (e.g., `E-DEC-HEIF-01`)
- [ ] Dokumentacja kodów błędów

**Deliverable:** `crates/picalizer-core/src/error.rs`

---

## 🚀 Faza 1: MVP CLI

**Cel:** Działający CLI do konwersji HEIC → JPG/PNG/WebP z podstawowymi opcjami

### 1.1 Core: Decoding

- [ ] Trait `ImageDecoder`

  ```rust
  pub trait ImageDecoder {
      fn decode(&self, data: &[u8]) -> Result<DecodedImage>;
      fn supports_format(data: &[u8]) -> bool;
  }
  ```

- [ ] Implementacja `HeifDecoder` (libheif-rs)
  - [ ] Magic bytes validation
  - [ ] Primary image selection (multi-page)
  - [ ] ICC profile extraction
- [ ] Implementacja `JpegDecoder` (image crate)
- [ ] Implementacja `PngDecoder` (image crate)
- [ ] Implementacja `WebpDecoder` (image crate lub webp)
- [ ] Format auto-detection (magic bytes)

**Tests:**

- [ ] Dekodowanie HEIC 10-bit z ICC
- [ ] Dekodowanie JPEG z EXIF Orientation
- [ ] Obsługa uszkodzonych plików

### 1.2 Core: Color Management

- [ ] Wrapper dla `lcms2`

  ```rust
  pub struct ColorConverter {
      transform: Transform,
  }
  
  pub enum IccPolicy {
      Auto,      // Use source ICC or fallback to sRGB
      Srgb,      // Force sRGB
      DisplayP3, // Force Display P3
      None,      // No conversion
  }
  ```

- [ ] Konwersja ICC → sRGB
- [ ] Fallback dla brakujących/uszkodzonych profili
- [ ] 10/12-bit → 8-bit z ditheringiem (ordered)

**Tests:**

- [ ] Conversion accuracy (ΔE < 2.0 dla sRGB)
- [ ] Fallback handling

### 1.3 Core: Resizing

- [ ] Integracja `fast_image_resize`
- [ ] Implementacja `ResizeSpec`:

  ```rust
  pub enum ResizeSpec {
      LongestEdge(u32),        // e.g., 4096
      Box { width: u32, height: u32 },
      Scale(f32),              // e.g., 0.5
      None,
  }
  ```

- [ ] Filtry: Lanczos3 (default), Catmull-Rom
- [ ] Aspect ratio preservation

**Tests:**

- [ ] Resize accuracy (pixel-level checks)
- [ ] Edge cases (1x1, very large images)

### 1.4 Core: EXIF Handling

- [ ] Czytanie EXIF z kamadak-exif
- [ ] Autorotacja według Orientation tag
- [ ] Kopiowanie EXIF do wyjścia
- [ ] Ustawianie Orientation=1 po rotacji
- [ ] Opcja `strip-gps`

**Tests:**

- [ ] Orientation handling (wszystkie 8 przypadków)
- [ ] EXIF preservation
- [ ] GPS stripping

### 1.5 Core: Encoding

- [ ] Trait `ImageEncoder`

  ```rust
  pub trait ImageEncoder {
      fn encode(&self, image: &ProcessedImage, opts: &EncodeOptions) -> Result<Vec<u8>>;
  }
  ```

- [ ] `JpegEncoder` (mozjpeg)
  - [ ] Quality mapping (1-100)
  - [ ] Subsampling control (4:4:4, 4:2:0)
  - [ ] Optimize Huffman, trellis
- [ ] `PngEncoder` (png crate)
  - [ ] Compression level control
- [ ] `WebpEncoder` (libwebp)
  - [ ] Lossy/lossless
  - [ ] Quality mapping

**Tests:**

- [ ] JPEG quality consistency
- [ ] WebP size vs quality trade-off

### 1.6 Core: Pipeline Integration

- [ ] `Pipeline::convert_single()`

```rust
pub fn convert_single(
    input: &Path,
    output: &Path,
    opts: &ConvertOptions,
) -> Result<ConversionReport>
```

- [ ] Sekwencja: decode → color → rotate → resize → encode → write
- [ ] EXIF transfer
- [ ] Error handling i partial recovery

**Tests:**

- [ ] End-to-end conversion
- [ ] Error propagation

### 1.7 Core: Batch Processing

- [ ] `fs::walker` - rekurencyjne skanowanie
- [ ] File filtering (rozszerzenia + magic bytes)
- [ ] `jobs::queue` - thread pool (rayon lub własny)
- [ ] Progress tracking
- [ ] `convert_many()` API

**Tests:**

- [ ] Batch processing 100+ plików
- [ ] Thread safety

### 1.8 Core: Naming Templates

- [ ] Parser szablonów: `{name}`, `{w}`, `{h}`, `{date_original}`, `{counter}`
- [ ] Collision handling (rename, skip, overwrite)
- [ ] Path sanitization

**Tests:**

- [ ] Template expansion
- [ ] Collision resolution

### 1.9 Core: Logging (NDJSON)

- [ ] NDJSON formatter
- [ ] Event types: start, progress, warning, error, done
- [ ] Zapis do `picalizer.last.log`
- [ ] Raport końcowy (CSV z błędami)

**Example:**

```json
{"ts":"2025-10-29T12:00:02Z","level":"info","event":"start","inputs":523}
{"ts":"2025-10-29T12:00:03Z","level":"warn","file":"IMG_0007.HEIC","msg":"invalid ICC, using sRGB"}
```

### 1.10 CLI: Interface

- [ ] Clap argument parsing
- [ ] Komendy: `convert`, `probe`, `preset`
- [ ] Example:
  ```bash
  picalizer convert input/ -o output/ \
    --format jpg --quality 92 \
    --resize 4096x0 --preserve-exif \
    --icc srgb --threads 6 -r
  ```
- [ ] Progress bar (indicatif)
- [ ] Verbose/quiet modes

**Tests:**

- [ ] CLI argument validation
- [ ] Integration tests

### 1.11 Preset System (TOML)

- [ ] Preset struktura:

  ```toml
  [preset]
  name = "JPG – fotografika 90%"
  format = "jpg"
  quality = 90
  icc = "srgb"
  subsampling = "444"
  exif = "preserve"
  resize = "long=4096"
  dither = "ordered"
  naming = "{date_original}_{name}.{ext}"
  ```

- [ ] Deserializacja (serde)
- [ ] Preset loading z `~/.config/picalizer/presets/` lub `%APPDATA%\Picalizer\presets\`
- [ ] CLI commands: `preset list`, `preset save`, `preset load`

**Deliverable:** Działający CLI z pełną funkcjonalnością MVP

---

## 🖥️ Faza 2: GUI

**Cel:** Prosty, użyteczny GUI (Iced)

### 2.1 GUI Foundation

- [ ] Setup Iced workspace
- [ ] Dark theme (neutralny, minimalistyczny)
- [ ] Podstawowa struktura: `Message`, `State`, `update()`, `view()`
- [ ] Window configuration (rozmiar, tytuł, ikona)

### 2.2 Main View

- [ ] **Drag & Drop** (pliki i foldery)
  - [ ] File picker dialog (fallback)
  - [ ] Licznik znalezionych obrazów
- [ ] **Format Selector** (JPG/PNG/WebP radio buttons)
- [ ] **Quality Slider** (1-100, z preview wartości)
- [ ] **Resize Options**
  - [ ] Radio: Longest edge / Box / Scale / None
  - [ ] Numeric inputs
- [ ] **Metadata Checkboxes**
  - [ ] [x] Preserve EXIF
  - [ ] [x] Preserve ICC
  - [ ] [ ] Strip GPS
- [ ] **Naming Template** (text input + preset dropdown)
- [ ] **Output Directory** (path input + browse button)
- [ ] **Start Button**

### 2.3 Queue View

- [ ] Lista plików z postępem per plik
  - [ ] Ikona statusu (pending/processing/done/error)
  - [ ] Progress bar
  - [ ] File size
- [ ] Łączny progress bar
- [ ] ETA display
- [ ] Pause/Resume/Cancel buttons

### 2.4 Settings View

- [ ] Thread count slider
- [ ] Default ICC profile (dropdown)
- [ ] Overwrite policy (skip/rename/overwrite)
- [ ] Default preset selection
- [ ] Log file location

### 2.5 GUI-Core Integration

- [ ] Komunikacja GUI ↔ Core (channels)
- [ ] Background processing (tokio async runtime)
- [ ] Progress updates do GUI (non-blocking)
- [ ] Error handling i UI feedback

### 2.6 Optional: Preview Panel

- [ ] Before/After thumbnail (256x256)
- [ ] Color profile indicator
- [ ] Output size estimate

**Deliverable:** Działający GUI z pełną funkcjonalnością

---

## 🎨 Faza 3: Rozszerzenia i jakość

**Cel:** AVIF, advanced features, polish

### 3.1 AVIF Support

- [ ] `AvifEncoder` (ravif)
  - [ ] Quality → cq mapping
  - [ ] Speed presets (4-8)
  - [ ] Chroma subsampling control
- [ ] Update CLI i GUI (AVIF jako format wyjściowy)
- [ ] Benchmarki jakości vs rozmiar

### 3.2 Advanced Dithering

- [ ] Blue-noise dithering (10/12-bit → 8-bit)
- [ ] Dither presets: none / ordered / blue-noise
- [ ] Quality comparison tests

### 3.3 Additional Input Formats

- [ ] TIFF decoder (optional)
- [ ] BMP decoder (optional)
- [ ] JXL decoder (experimental, jeśli libjxl dostępne)

### 3.4 Quality Testing Suite

- [ ] Zestaw referencyjny obrazów:
  - [ ] iPhone HEIC (różne generacje)
  - [ ] Android HEIF
  - [ ] Panoramy, HDR 10-bit
- [ ] ΔE2000 color difference measurement
- [ ] Banding detection (gradient statistics)
- [ ] SSIM/PSNR metrics
- [ ] Automated regression tests

### 3.5 Performance Optimization

- [ ] SIMD optimization review
- [ ] Memory pooling dla dużych obrazów
- [ ] Streaming decoding dla mega-resolution
- [ ] Benchmark suite (criterion)

### 3.6 Security Hardening

- [ ] Fuzz testing (cargo-fuzz)
  - [ ] Decoder fuzzing
  - [ ] Template parser fuzzing
- [ ] Memory limits enforcement
- [ ] Path traversal prevention
- [ ] Timeout watchdogs dla dekoderów

### 3.7 Documentation

- [ ] API documentation (rustdoc)
- [ ] User manual (GitBook lub mdBook)
- [ ] Architecture documentation
- [ ] Contributing guide
- [ ] Changelog

---

## 📦 Dependency Management

### Core Dependencies (Cargo.toml)

```toml
[workspace.dependencies]
# Image I/O
libheif-rs = "1.0"
image = "0.25"
mozjpeg = "0.10"
webp = "0.3"
ravif = "0.12"

# Image processing
fast_image_resize = "4.0"
lcms2 = "6.0"

# Metadata
kamadak-exif = "0.6"

# GUI
iced = "0.12"

# CLI
clap = { version = "4.5", features = ["derive"] }
indicatif = "0.17"

# Utilities
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
thiserror = "1.0"
anyhow = "1.0"
rayon = "1.10"
log = "0.4"
env_logger = "0.11"

# Testing
criterion = "0.5"
```

### Feature Flags Strategy

```toml
[features]
default = ["avif", "gui"]
avif = ["ravif"]
gui = ["iced"]
vendored = ["libheif-rs/vendored", "lcms2/static"]  # For bundling
```

---

## ✅ Kryteria jakości

### Performance Targets (Single-threaded)

| Operacja | Input | Output | Target |
|----------|-------|--------|--------|
| HEIC decode | 4000x3000 10-bit | RGBA8 | < 200ms |
| Resize | 4000x3000 → 1920x1440 | Lanczos3 | < 100ms |
| JPEG encode | 1920x1440 RGBA8 | Q90 | < 150ms |
| End-to-end | 4000x3000 HEIC | 1920x1440 JPG | < 500ms |

### Quality Targets

- **Color accuracy:** ΔE2000 < 2.0 dla sRGB conversion
- **EXIF preservation:** 100% kluczowych tagów (DateTime, ISO, FNumber, etc.)
- **No visual banding:** Gradient smoothness score > 0.95

### Reliability

- **Crash resistance:** 0 crashes na 10,000 diverse images
- **Error recovery:** Partial batch completion przy błędach
- **Memory safety:** No memory leaks (valgrind clean)

---

## 🔄 Infrastruktura CI/CD

### GitHub Actions Workflows

#### `.github/workflows/ci.yml`

```yaml
name: CI

on: [push, pull_request]

jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
        rust: [stable, nightly]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}
      - run: cargo test --all-features
      - run: cargo clippy -- -D warnings
      
  benchmark:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo bench --no-fail-fast
```

#### `.github/workflows/release.yml`

- [ ] Automated builds dla Windows/Linux/macOS
- [ ] Cross-compilation setup
- [ ] Asset bundling (DLLs na Windows)
- [ ] GitHub Releases automation
- [ ] Checksum generation

### Security

- [ ] Dependabot configuration
- [ ] `cargo audit` w CI
- [ ] License compliance checks (`cargo-license`)

---

## 📊 Milestones

### M1: Core MVP (8-10 tygodni)
- CLI działające z HEIC → JPG/PNG/WebP
- Podstawowe quality handling
- Batch processing
- NDJSON logging

### M2: GUI Release (4-6 tygodni po M1)
- Działający GUI (Iced)
- Drag & drop
- Queue management
- Preset system w GUI

### M3: Production Ready (4-6 tygodni po M2)
- AVIF support
- Quality testing suite
- Security hardening
- Dokumentacja
- Windows installer (MSI)
- Linux AppImage

---

## 🚧 Znane wyzwania i ryzyka

### Wysokie ryzyko

1. **libheif bundling na Windows**
   - Mitygacja: Wczesne testy bundlingu DLL, rozważenie statycznego linkowania
   
2. **ICC profile edge cases**
   - Mitygacja: Comprehensive test suite z diverse profiles

3. **GUI responsiveness podczas przetwarzania**
   - Mitygacja: Proper async architecture, progress throttling

### Średnie ryzyko

1. **Cross-platform testing**
   - Mitygacja: CI/CD na trzech platformach od początku

2. **Memory usage dla bardzo dużych obrazów**
   - Mitygacja: Streaming processing, memory limits

---

## 📝 Notatki implementacyjne

### Priorytetyzacja

**Must have (MVP):**
- HEIC/HEIF → JPG/PNG/WebP
- EXIF preservation
- Quality control
- Batch processing
- CLI

**Should have:**
- GUI
- Preset system
- Advanced resize filters

**Nice to have:**
- AVIF
- Blue-noise dithering
- Preview panel
- TIFF/BMP support

### Code Style

- **Rustfmt:** Enforce w CI
- **Clippy:** Pedantic level, wszystkie warningi jako errory w CI
- **Documentation:** Public API 100% dokumentowane
- **Tests:** Coverage > 80% dla core

---

## 🎯 Następne kroki (immediate actions)

1. **Week 1-2:**
   - [ ] Setup workspace (Faza 0.1)
   - [ ] Research & PoC dla kluczowych bibliotek (Faza 0.2)
   - [ ] Zdefiniowanie error handling (Faza 0.3)

2. **Week 3-4:**
   - [ ] Implementacja dekoderów (Faza 1.1)
   - [ ] Color management (Faza 1.2)

3. **Week 5-6:**
   - [ ] Resizing (Faza 1.3)
   - [ ] EXIF handling (Faza 1.4)

---

**Aktualizuj ten dokument regularnie w miarę postępu projektu!** 🚀
