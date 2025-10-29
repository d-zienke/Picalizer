# Picalizer — Windows setup and build guide (.exe)

This guide walks you through building and packaging Picalizer for Windows 10/11 as a convenient .exe with the GUI.

> TL;DR
> - Install tools (Rust MSVC, VS Build Tools, NASM)
> - Install native libs with vcpkg (libheif, lcms2)
> - Build the GUI: `cargo build --release -p picalizer-gui`
> - Copy DLLs next to the .exe and zip `dist\\picalizer-win64`

---

## 1) Prerequisites

- Windows 10/11 x64
- Admin rights for installing tools

### 1.1 Install Rust (MSVC toolchain)

- Download and install: https://rustup.rs
- During installation select: `default host triple: x86_64-pc-windows-msvc`
- After installation, verify in a new PowerShell:

```powershell
rustc -V
cargo -V
```

You should see versions (e.g. 1.90.x).

### 1.2 Visual Studio C++ Build Tools

- Install "Microsoft C++ Build Tools" (free):
  - https://visualstudio.microsoft.com/visual-cpp-build-tools/
  - Select components:
    - MSVC v143 (or newer) toolset
    - Windows 10/11 SDK

### 1.3 NASM (required by mozjpeg)

- Download NASM for Windows: https://www.nasm.us/pub/nasm/releasebuilds/
- Add the installation directory to the PATH (System Properties → Environment Variables → PATH)
- Verify:

```powershell
nasm -v
```

---

## 2) Clone the repository

```powershell
# Choose a directory (example: C:\src)
cd C:\src

git clone https://github.com/your-account/picalizer.git
cd picalizer
```

If you already have the repo locally, just copy it to Windows.

---

## 3) Native dependencies via vcpkg (libheif, lcms2)

Picalizer uses libheif (HEIC/HEIF decoder) and lcms2 (ICC color management). On Windows we’ll install them via vcpkg.

### 3.1 Install vcpkg

```powershell
cd C:\
git clone https://github.com/microsoft/vcpkg.git
cd vcpkg
.\nbootstrap-vcpkg.bat
```

Optionally integrate globally:

```powershell
.\nvcpkg integrate install
```

### 3.2 Install libraries (x64)

```powershell
.\nvcpkg install libheif[libde265,libaom,dav1d]:x64-windows lcms:x64-windows
```

This installs:
- libheif (+ AV1/HEVC decoders via libaom, dav1d, libde265)
- lcms2

### 3.3 Expose pkg-config files (so Rust can find libs)

Many vcpkg ports ship `.pc` files. Export path for the current terminal session:

```powershell
$env:PKG_CONFIG_PATH = "C:\\vcpkg\\installed\\x64-windows\\lib\\pkgconfig"
$env:PKG_CONFIG_PATH
```

If you want this permanently, add it to System Environment Variables.

> Note: If libheif’s `.pc` file is missing, you can point the build script directly to the library and headers using these variables (supported by libheif-sys):
> - `LIBHEIF_NO_PKG_CONFIG=1`
> - `LIBHEIF_LIB_DIR=C:\\vcpkg\\installed\\x64-windows\\lib`
> - `LIBHEIF_INCLUDE_DIR=C:\\vcpkg\\installed\\x64-windows\\include`
> 
> Example (PowerShell):
> ```powershell
> $env:LIBHEIF_NO_PKG_CONFIG = "1"
> $env:LIBHEIF_LIB_DIR = "C:\\vcpkg\\installed\\x64-windows\\lib"
> $env:LIBHEIF_INCLUDE_DIR = "C:\\vcpkg\\installed\\x64-windows\\include"
> ```

---

## 4) Build the GUI .exe

From the repository root:

```powershell
# (Optional) enable static lcms2 to reduce runtime DLLs
# cargo build --release -p picalizer-gui --features "lcms2/static"

# Standard build
cargo build --release -p picalizer-gui
```

If everything is set up, you’ll get:
- `target\release\picalizer-gui.exe`

Run it to verify (from PowerShell):

```powershell
.\n target\release\picalizer-gui.exe
```

If you see errors about missing DLLs at runtime, proceed to packaging.

---

## 5) Package the app (bundle required DLLs)

Windows needs the native DLLs in the same folder as the .exe. Copy required runtime DLLs from vcpkg to a `dist` folder.

```powershell
$new = "dist\picalizer-win64"
ni $new -ItemType Directory -Force | Out-Null
cp target\release\picalizer-gui.exe $new

# Copy DLLs from vcpkg (adjust list to what you have in C:\vcpkg\installed\x64-windows\bin)
$bin = "C:\\vcpkg\\installed\\x64-windows\\bin"
$libs = @(
  "heif.dll",
  "libde265.dll",
  "dav1d.dll",
  "aom.dll",
  "lcms2.dll",
  "webp.dll", "webpdemux.dll", "webpmux.dll"
)

foreach ($l in $libs) { if (Test-Path "$bin\$l") { cp "$bin\$l" $new } }

# Optional: copy MSVC runtime if needed (usually installed by the system)
```

Add project docs and licenses:

```powershell
cp LICENSE $new
cp README.md $new
cp THIRD_PARTY.md $new  # if present
```

Create a ZIP for distribution:

```powershell
Compress-Archive -Path $new\* -DestinationPath dist\picalizer-win64.zip -Force
```

You can now distribute `dist\picalizer-win64.zip` — the user can unzip and run `picalizer-gui.exe`.

> Tip: To verify missing dependencies, you can use tools like "Dependencies" (https://github.com/lucasg/Dependencies) to inspect `picalizer-gui.exe` and see which DLLs are required.

---

## 6) Optional: CLI build

```powershell
cargo build --release -p picalizer-cli
cp target\release\picalizer.exe dist\picalizer-win64
```

The CLI will also need the same DLLs (libheif, lcms2, etc.).

---

## 7) Optional: MSI installer (WiX)

If you want a true installer:
- Install WiX Toolset: https://wixtoolset.org/
- Use `cargo-wix` to generate MSI:

```powershell
cargo install cargo-wix
cargo wix init  # generates wix template
cargo wix
```

You will need to add the DLLs to the WiX manifest so they’re installed next to the .exe.

---

## 8) Troubleshooting

- `The system library libheif was not found` during build
  - Ensure vcpkg is installed
  - Set `PKG_CONFIG_PATH=C:\\vcpkg\\installed\\x64-windows\\lib\\pkgconfig`
  - Or set: `LIBHEIF_NO_PKG_CONFIG=1`, `LIBHEIF_LIB_DIR`, `LIBHEIF_INCLUDE_DIR`

- Runtime error: `No decoding plugin installed` (HEIC)
  - Ensure `heif.dll` and decoder DLLs (`libde265.dll` and/or `dav1d.dll`/`aom.dll`) are next to the .exe

- Missing `nasm` error while building mozjpeg
  - Install NASM and ensure it’s on PATH

- Black window / rendering issues in GUI
  - Update GPU drivers; Iced uses WGPU (DirectX/ANGLE). Try running with `WGPU_BACKEND=dx12` or `vulkan` as env var.

---

## 9) Quick checklist

- [ ] Rust MSVC installed (`rustc -V`)
- [ ] VS Build Tools (MSVC toolset + Windows SDK)
- [ ] NASM installed (`nasm -v`)
- [ ] vcpkg installed & `libheif` + `lcms` for `x64-windows`
- [ ] `PKG_CONFIG_PATH` set or `LIBHEIF_*` vars exported
- [ ] `cargo build --release -p picalizer-gui` succeeds
- [ ] `.exe` runs after copying DLLs from `C:\vcpkg\installed\x64-windows\bin`
- [ ] ZIP created in `dist\picalizer-win64.zip`

---

If anything is unclear or fails on your setup, ping me with the exact error text — podam gotowe komendy do uruchomienia krok po kroku.
