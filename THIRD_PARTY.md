# Сторонние компоненты

| Компонент | Лицензия / исходники | Тексты в комплекте |
|---|---|---|
| FFmpeg/FFprobe N-126168-gb16b5f2a01 | Эта сборка включает `--enable-gpl --enable-version3`, GPL v3 or later. [Проект](https://ffmpeg.org/), [исходники соответствующего коммита](https://github.com/FFmpeg/FFmpeg/tree/b16b5f2a01). Конфигурация сборки перечислена в BUILD.txt | `tools/ffmpeg/COPYING.GPLv3`, `tools/ffmpeg/BUILD.txt` |
| Pandoc 3.14 | GPL v2 or later; [релиз и исходники](https://github.com/jgm/pandoc/releases/tag/3.14) | `tools/pandoc/COPYING.rtf`, `tools/pandoc/COPYRIGHT.txt` |
| LibreOffice 26.8.3 | MPL 2.0 и LGPL v3+, дополнительные компоненты имеют собственные условия. [Лицензии проекта](https://www.libreoffice.org/about-us/licenses/), [исходные дистрибутивы](https://download.documentfoundation.org/libreoffice/src/) | `tools/libreoffice/license.txt`, `LICENSE.html`, `NOTICE` и штатные license/readme файлы |
| Microsoft Visual C++ runtime x64 | Официальные распространяемые DLL установленного Visual Studio; [условия Microsoft 2026](https://visualstudio.microsoft.com/license-terms/vs2026-ga-visualcpp-v14-redist-runtime/) | `tools/libreoffice/MSVC-REDIST-LICENSE.docx` и страница `.html` |
| Rust-зависимости | Версии зафиксированы Cargo.lock; image, zip, tar, flate2, bzip2, lzma-rust2, zstd, sevenz-rust2, serde_json, calamine, rust_xlsxwriter и транзитивные библиотеки | `licenses/crates.json`, `licenses/crates/ИМЯ-ВЕРСИЯ/` |

Папка `licenses` создаётся скриптом упаковки из исходных Cargo-пакетов: сохраняются заявленные лицензии, ссылки на репозитории и доступные LICENSE/COPYING/NOTICE-файлы. Контрольные суммы комплектных EXE и источники: `tools/manifest.json`; контрольные суммы всего комплекта: `SHA256SUMS.txt`.

Лицензии сторонних инструментов продолжают действовать при их передаче другим пользователям. Эта папка и указатели на исходники должны сопровождать комплект.
