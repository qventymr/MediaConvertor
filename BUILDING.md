# Building

The application targets Windows 10/11 x64. Build with Rust 1.93 or newer, MSVC Build Tools, the Windows SDK and PowerShell 7.4 or newer. Inno Setup 7 is needed for the installer.

## Application

```powershell
cargo build --release --locked
```

The GUI, console application and Explorer handler are written to `target/x86_64-pc-windows-msvc/release`.

## Conversion tools

The packaged application uses FFmpeg/FFprobe, Pandoc and LibreOffice from its own `tools` folder. To prepare them, provide a folder containing `ffmpeg.exe` and `ffprobe.exe`:

```powershell
pwsh -File scripts/fetch-tools.ps1 -FfmpegSource 'C:\Tools\FFmpeg\bin'
```

The script downloads pinned Pandoc and LibreOffice versions and copies the Microsoft x64 CRT redistributables from an installed Visual Studio. Use `-CrtSource` to specify another official `Microsoft.VC*.CRT` directory. See [DOWNLOADS.md](DOWNLOADS.md) for versions and checksums, and [THIRD_PARTY.md](THIRD_PARTY.md) for licenses.

## Package

Populate the Cargo cache once before using the offline packaging script:

```powershell
cargo fetch --locked
pwsh -File scripts/package.ps1 -SkipArchive
pwsh -File scripts/build-installer.ps1 -ISCC 'C:\Tools\Inno Setup 7\ISCC.exe'
```

The portable folder, installer and SHA256 checksum are written to `dist`. Leave out `-SkipArchive` to also create a portable ZIP. Existing tools in `dist/MediaConvertor/tools` can be reused when the root `tools` directory is absent.

To keep build artifacts outside the project, set `CARGO_TARGET_DIR` to a dedicated temporary directory before running the commands.

## Verification

```powershell
cargo fmt --all -- --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release --all-targets
pwsh -File scripts/verify-installer.ps1 -Installer 'dist/MediaConvertor-0.2.2-Setup-x64.exe'
```

The installer check temporarily registers a test copy, exercises its Explorer menu, uninstalls it and restores the previous menu. It refuses to replace an existing installation. Further conversion checks and known limits are documented in [TESTING.md](TESTING.md).
