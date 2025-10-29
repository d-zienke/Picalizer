# Picalizer — koncepcja „pro-quality” konwertera obrazów (Rust, MIT, offline)

Minimalistyczny z wierzchu, solidny jak kowadło w środku. Priorytet: **jakość** i **przydatność**. Windows — „must have”, Linux — „nice to have”. Zero chmury, zero telemetrii, pełna przejrzystość.

---

## Cel produktu (krótko i bez poezji)

* **HEIC/HEIF → JPG/PNG/WebP/AVIF** w jakości kontrolowanej, z poprawnym ICC/EXIF i orientacją.
* **Batch** i **rekurencja folderów**, profilowane **presety** i precyzyjny **resize**.
* Stabilna, jednoukładowa binarka z dołączonymi bibliotekami (Windows).

---

## Zasady jakości (non-negotiable)

1. **Wierność kolorów**: odczyt profilu źródłowego, konwersja przez **lcms2** do zadanej przestrzeni (domyślnie sRGB), zachowanie lub usuwanie ICC na życzenie.
2. **Metadane jak w sejfie**: kopiowanie **EXIF/XMP** 1:1 (z korektą Orientation), opcja strip.
3. **Głębia bitowa**: redukcja 10/12-bit → 8-bit z **ditheringiem** (ordered/blue-noise) zamiast brutalnego obcięcia.
4. **Resampling**: filtry klasy premium (Lanczos3, Catmull-Rom).
5. **Kompresja**: **mozjpeg** (JPG), **libwebp**, **libaom/rav1e** (AVIF) — jawne mapowanie jakości.
6. **Bezpieczeństwo**: weryfikacja magic bytes, limity rozmiarów, sandbox zapisu, brak zdalnych połączeń.

---

## Stack techniczny

### Rdzeń (Rust, `crates/core`)

* **Dekodery**:

  * HEIC/HEIF przez `libheif` (Windows: bundlowane DLL; Linux: statycznie lub AppImage).
  * Dodatkowo: PNG (`libpng`), JPEG (libjpeg-turbo), WebP (`libwebp`), TIFF (opcjonalnie `libtiff`).
* **Przetwarzanie**:

  * Resize: `libvips` (przez `vips-rs`) **albo** wariant „native”: `fast_image_resize` + własne filtry.
  * Kolor: **lcms2** z prostym API (input ICC → sRGB/Display P3/None).
  * Dithering: własna implementacja ordered + opcjonalny blue-noise.
* **Koder**:

  * JPG: `mozjpeg` (subsampling: 4:4:4 / 4:2:0, „trellis”, „optimize huffman”).
  * WebP: lossless/lossy; kontrola `method`, `sns`, `auto-filter`.
  * AVIF: `libaom` (jakość ↔ Q, `--speed`), alternatywnie `rav1e` dla OSS-purity.

### CLI (`crates/cli`)

* Jedna binarka `picalizer.exe` (Windows) / `picalizer` (Linux).
* Komendy: `convert`, `probe` (info o pliku), `preset`.
* Log NDJSON (+ plik `picalizer.last.log`).

### GUI (proste i ładne)

* **Iced** (MIT, czyste Rust) — niskie wymagania, szybkie do utrzymania, łatwe do „podrasowania” później.
  Alternatywa rezerwowa na przyszłość: **Slint** (też minimalny narzut).
* GUI jest cienką skórką nad modułem `core`: kolejka zadań, preset, postępy, podgląd miniatury.

---

## Architektura (warstwy i przepływ)

```
[GUI (Iced)]  ←→  [CLI]  ←→  [core::pipeline] → [codecs/colorman/resize/exif]
                                          ↓
                                    [fs::walker]  [jobs::queue]  [log]
```

1. **fs::walker**: skanuje pliki / foldery, filtruje po rozszerzeniach i nagłówkach (magiczne bajty).
2. **jobs::queue**: kolejka robocza, limit równoległości = `min(N rdzeni, user_limit)`.
3. **pipeline**:

   * decode → color convert (ICC) → transform (autorotate, resize, strip/preserve EXIF) → encode → write.
4. **exif/xmp**: kopia i korekta Orientation; daty plików (mtime) przeniesione opcjonalnie.
5. **naming**: generator nazw (szablony: `{name}`, `{w}`, `{h}`, `{date_original}`, `{counter}`).

---

## Obsługiwane formaty (MVP → +)

**Wejście (MVP):** HEIC/HEIF, JPEG, PNG, WebP.
**Wyjście (MVP):** JPEG, PNG, WebP.
**Po MVP:** AVIF (out), TIFF (in/out), BMP (out), JXL (eksperymentalnie — zależnie od libjxl).

---

## Interfejs użytkownika (MVP)

**Ekran główny**

* Drag&drop plików/folderów, licznik znalezionych obrazów.
* Selektor wyjścia: **Format** (JPG/PNG/WebP), **Jakość** (slider/num), **Resize** (dłuższy bok / szer.×wys. / %).
* **Metadane**: [x] zachowaj EXIF, [x] zachowaj ICC, [ ] strip GPS.
* **Nazwy**: preset (np. `{name}_{w}x{h}.{ext}`), docelowy folder.
* **Kolejka**: lista z postępem per plik, łączny postęp i ETA.
* **Tryb cichy**: brak modalów, tylko log i ikona statusu.

**Podgląd miniatur (opcjonalnie)**

* Mały panel „przed/po” dla 1 zaznaczonego pliku (profil ICC i rozmiar wyjścia).

**Ustawienia**

* Limit wątków, profil domyślny (ICC), polityka nadpisywania (skip/rename/overwrite), domyślny preset.

---

## CLI — przykładowe interfejsy

```
picalizer convert "D:\iPhoneDump" --out "D:\Converted" ^
  --format jpg --quality 92 --resize 4096x0 ^
  --preserve-exif --icc=srgb --threads 6 --recursive --name "{date_original}_{name}.{ext}"

picalizer probe "IMG_1234.HEIC" --json

picalizer preset save "jpg_photo" ^
  --format jpg --quality 90 --icc=srgb --subsampling 444 --preserve-exif
```

---

## Presety (TOML w `%APPDATA%\Picalizer\presets\`)

`jpg_photo.toml`

```toml
name = "JPG – fotografika 90%"
format = "jpg"
quality = 90
icc = "srgb"          # auto|srgb|display-p3|none
subsampling = "444"   # 420|422|444
exif = "preserve"     # preserve|strip|strip-gps
resize = "long=4096"  # long=px | box=WxH | scale=%
dither = "ordered"    # none|ordered|blue-noise
naming = "{date_original}_{name}.{ext}"
```

---

## Mapowanie „jakości” (konkret, nie magia)

* **JPEG (mozjpeg)**: `quality 1–100` + `optimize huffman` + `trellis` (on dla >75), `subsampling` domyślnie 4:2:0; dla presetów pro – 4:4:4.
* **WebP**: `q=0–100`, `method=6` (domyślnie), `auto-filter` on przy q 60–85, lossless = `-lossless`.
* **AVIF** (po MVP): `cq` ↔ suwak jakości, `speed 4–8`, `chroma subsampling` kontrolowane per preset.

---

## Edge cases i polityki

* **Autorotacja**: zawsze na wejściu interpretuj EXIF Orientation → zapisuj wyprostowany obraz, a w EXIF ustaw `Orientation=1`.
* **Live Photos**: ignoruj wideo; jeśli plik HEIC ma sekwencję, wybierz primary image.
* **Wielostronicowe HEIF**: obrabiaj tylko primary (MVP).
* **GPS**: opcja `strip-gps` usuwa tagi lokalizacyjne, reszta EXIF pozostaje.
* **Nazwy plików**: kolizje → `_1`, `_2`… lub tryb `skip`.
* **Błędy częściowe**: uszkodzony plik nie zatrzymuje batcha; status w logu, kod wyjścia ≠ 0 jeśli jakieś pliki padły.

---

## Wydajność i bezpieczeństwo

* **Równoległość**: kolejka z pulą wątków; dekompresja/konwersja/kompresja w potokach.
* **Limit pamięci**: przetwarzanie strumieniowe; brak trzymania pełnego batcha w RAM.
* **Watchdog**: limity na rozmiar wejściowy (np. > 300 MP → ostrzeżenie), timeouts na dekodery.
* **Sandbox zapisu**: zapis tylko do katalogu docelowego lub jego podkatalogów.

---

## Logowanie i diagnostyka

* **NDJSON** (jedna linia = jeden event).
  Przykład:

  ```json
  {"ts":"2025-10-29T12:00:02Z","level":"info","event":"start","inputs":523}
  {"ts":"2025-10-29T12:00:03Z","level":"warn","file":"IMG_0007.HEIC","msg":"invalid ICC, using sRGB"}
  {"ts":"2025-10-29T12:00:04Z","level":"error","file":"IMG_0101.HEIC","code":"decode_failed"}
  {"ts":"2025-10-29T12:08:10Z","level":"info","event":"done","ok":520,"failed":3}
  ```
* **Raport końcowy**: statystyki + CSV z błędami (ścieżka, kod, komunikat).

---

## Struktura repo

```
picalizer/
├─ LICENSE                  # MIT
├─ README.md
├─ THIRD_PARTY.md           # licencje libów
├─ Cargo.toml               # workspace
├─ crates/
│  ├─ core/
│  │  ├─ src/
│  │  │  ├─ lib.rs
│  │  │  ├─ pipeline.rs
│  │  │  ├─ decode/
│  │  │  │  ├─ heif.rs
│  │  │  │  ├─ jpeg.rs
│  │  │  │  └─ png.rs
│  │  │  ├─ encode/
│  │  │  │  ├─ mozjpeg.rs
│  │  │  │  ├─ webp.rs
│  │  │  │  └─ avif.rs
│  │  │  ├─ color/icc.rs
│  │  │  ├─ resize/mod.rs
│  │  │  ├─ exif/mod.rs
│  │  │  ├─ naming.rs
│  │  │  └─ errors.rs
│  │  └─ Cargo.toml
│  └─ cli/
│     ├─ src/main.rs
│     └─ Cargo.toml
└─ apps/gui/
   ├─ Cargo.toml
   └─ src/main.rs   # Iced; cienka warstwa nad core
```

---

## API warstwy `core` (zarys)

```rust
pub struct ConvertOptions {
  pub out_format: OutputFormat,      // Jpeg|Png|Webp|Avif
  pub quality: Quality,              // JPEG/WebP/AVIF – typ bezpieczny
  pub resize: Option<ResizeSpec>,    // Long(u32)|Box{w,h}|Scale(f32)
  pub icc: IccPolicy,                // Auto|Srgb|DisplayP3|None
  pub exif: ExifPolicy,              // Preserve|Strip|StripGps
  pub subsampling: Subsampling,      // 420|422|444
  pub dither: Dither,                // None|Ordered|BlueNoise
  pub naming: NamingTemplate,        // "{date_original}_{name}.{ext}"
  pub overwrite: OverwritePolicy,    // Skip|Rename|Replace
  pub threads: usize,
}

pub fn convert_many(inputs: Vec<PathBuf>, output_dir: &Path, opts: &ConvertOptions) -> Result<Report>;
```

---

## Instalacja i dystrybucja

**Windows (główny target)**

* Build „self-contained”: `picalizer.exe` + folder `libs\` (libheif.dll, libde265/dav1d, mozjpeg.dll, libwebp.dll, lcms2.dll, ewent. vips*.dll).
* Instalator MSI z opcją „Add to Explorer context menu” (opcjonalnie).
* Brak wymagań sieciowych; działanie offline.

**Linux**

* **AppImage** z dołączonymi bibliotekami; alternatywnie paczka `.deb` + zależności z repo.

---

## Testy jakości

* **Zestaw referencyjny**: iPhone HEIC (różne generacje, portret, panorama, HDR 10-bit), Android HEIF, zwykłe JPEG/PNG.
* **Aspekty**: różnice kolorów (ΔE2000) vs oryginał po re-konwersji, zachowanie EXIF (lista kluczowych tagów), detekcja bandingu (statystyka gradientów).
* **„Fail fast”**: jeśli ICC uszkodzony → fallback sRGB + ostrzeżenie.

---

## Licencje i przejrzystość

* **Projekt**: MIT.
* **Biblioteki**: `libheif` (LGPL-3 z wyjątkami/ BSD-2/3 dla składników), `mozjpeg` (BSD-like), `libwebp` (BSD), `lcms2` (MIT), `libvips` (LGPL-2.1+).
* Plik `THIRD_PARTY.md` z pełnymi treściami licencji i wersjami binariów.
* Brak telemetrii, brak sieci, brak auto-update (wprost w README).

---

## Roadmap (3 krótkie etapy)

1. **MVP CLI (Windows-first)**

   * HEIC→JPG/PNG/WebP, EXIF/ICC, autorotate, resize (Lanczos), presety TOML, log NDJSON.
2. **GUI (Iced) + dystrybucja**

   * Prosty interfejs, kolejka, progress, AppImage/EXE/MSI.
3. **Jakość+**

   * AVIF out, dither blue-noise, strip-gps, pre-view mini, profile nazw, testy ΔE.

---

## Estetyka (skromnie, ale schludnie)

* Ciemny, neutralny motyw, typografia bez fajerwerków, **ikonografia prosta**.
* Język komunikatów: konkretny, zrozumiały; kody błędów krótkie (np. `E-DEC-HEIF-01`).
* Zero „wizardów” i czarów — suwak jakości, pola liczbowe, checkboxy. Tyle.

---

Picalizer ma być jak dobry nóż szefa kuchni: nie robi hałasu, nie miga, nie filozofuje — **tnie równo, czysto i przewidywalnie**.
