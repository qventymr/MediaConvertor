# MediaConvertor

Offline file converter for Windows 10/11 x64.

[Download the installer](https://github.com/qventymr/MediaConvertor/releases/latest)

Convert images, audio, video, archives, documents, spreadsheets and more from File Explorer. Choose a format in the **MediaConvertor** context menu; the result is saved next to the original without overwriting existing files. Longer conversions show a compact progress dialog with a cancel button.

## Usage

1. Download and run the installer. All conversion tools are included.
2. Right-click a file, open the **MediaConvertor** submenu and select a format.

On Windows 11, use **Show more options** or **Shift+F10**. Launch `mediaconvertor.exe` for the desktop interface.

## Development

Requires Rust 1.93+, MSVC Build Tools and the Windows SDK.

```powershell
cargo build --release --locked
```

[Build and package](BUILDING.md) · [Supported conversions](CONVERSION_STATUS.md) · [Third-party components](THIRD_PARTY.md)
