# Инструменты и зависимости 0.2

В готовый комплект включены все инструменты для реализованных направлений. При обычном использовании загрузок нет; файлы обрабатываются локально.

| Компонент | Версия / источник | Расположение |
|---|---|---|
| FFmpeg и FFprobe | Сборка N-126168-gb16b5f2a01-20260815; расположение исходных EXE задаётся параметром `-FfmpegSource` | `tools/ffmpeg` |
| Pandoc | [Официальный релиз 3.14](https://github.com/jgm/pandoc/releases/tag/3.14), Windows x64 ZIP | `tools/pandoc` |
| LibreOffice | [Официальный MSI 26.8.3](https://download.documentfoundation.org/libreoffice/stable/26.8.3/win/x86_64/), административная распаковка без установки в систему; встроенный Python/UNO | `tools/libreoffice` |
| Microsoft CRT x64 | Официальные DLL из установленного Visual Studio `VC/Redist/MSVC/14.51.36231/x64/Microsoft.VC145.CRT` | Рядом с LibreOffice и его Python |
| Rust crates | `image`, `serde_json`, `zip`, `tar`, `flate2`, `bzip2`, `lzma-rust2`, `zstd`, `sevenz-rust2`, `calamine`, `rust_xlsxwriter`; точные версии и транзитивные зависимости — Cargo.lock | Включены в EXE |

Pandoc ZIP проверен по SHA256 `0144b96e8c7b023fd382ec5ef5bdc475e873f1019d6fa72502492df2c9a94a3b`. LibreOffice MSI проверен по официальному `.sha256`: `0e6918c273eabbdbbd800ee0dacbbf130a14c13c2e4cec861b06dd59e015bf94`. Хеши скопированных EXE и источники записаны в `tools/manifest.json`, хеши всех файлов переносимого комплекта — в `SHA256SUMS.txt`.

`scripts/fetch-tools.ps1` воспроизводит копирование, загрузки и проверку архивов. Для другой установки Visual Studio можно задать `-CrtSource` с официальной папкой x64 CRT. Скрипт не меняет системную установку LibreOffice. Исходные ZIP/MSI остаются в игнорируемой папке `downloads`, в готовый комплект не входят. Приложение не использует установленные в системе 7-Zip/Pandoc/LibreOffice; 7-Zip применяется только независимыми проверками разработчика.

## Оставшиеся направления

383 пары `planned` не включены в меню. Для них нужны отдельная реализация и проверка, а не просто скачивание программы:

- MIDI: FluidSynth и лицензированный SoundFont.
- SVG/EPS, RAW/HDR/EXR, PSD/XCF, HEIC: профильные декодеры, растеризация и явные правила цвета/слоёв.
- PDF на входе и OCR: PDF/OCR-движок и языковые модели; сейчас реализован PDF-экспорт.
- RAR/CAB/CPIO/ARJ/LZH: безопасное чтение конкретных контейнеров; создание RAR отдельно от чтения.
- YAML/TOML, бинарные данные и SQLite: проверенные парсеры, схемы и пассивное чтение базы.
- Расширенные субтитры и графический SUB: полноценные парсеры или OCR.
- Другие электронные книги: Calibre/профильные движки без обхода DRM.
- Шрифты, 3D/CAD/USD, дисковые образы и геоданные: FontTools, Blender/Assimp/Open CASCADE/USD, QEMU и GDAL соответственно; эти интеграции не добавлены.

Точная доступность каждой пары и причина отсрочки находятся в [CONVERSION_STATUS.md](CONVERSION_STATUS.md). Лицензии включённых компонентов описаны в [THIRD_PARTY.md](THIRD_PARTY.md).
