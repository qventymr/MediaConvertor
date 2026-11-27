# Реестр конвертаций

Создан командой `mc-console catalog --markdown` из `FILE_CONVERSIONS.md`. `implemented` означает реализованный backend; результаты проверок и ограничения — в `TESTING.md`. Отложенные пары не предлагаются в списке конвертации.

| Источник | Результат | Статус | Backend / причина |
|---|---|---|---|
| archive/7z | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/7z | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/7z | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/7z | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/arj | archive/7z | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/arj | archive/tar | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/arj | archive/zip | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/bz2 | archive/gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/bz2 | archive/xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/bz2 | archive/zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/cab | archive/7z | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/cab | archive/tar | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/cab | archive/zip | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/cpio | archive/7z | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/cpio | archive/tar | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/cpio | archive/zip | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/gz | archive/bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/gz | archive/xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/gz | archive/zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/lzh | archive/7z | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/lzh | archive/tar | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/lzh | archive/zip | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/rar | archive/7z | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/rar | archive/tar | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/rar | archive/tar.gz | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/rar | archive/zip | planned | нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.) |
| archive/tar | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar | archive/tar.bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar | archive/tar.zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.bz2 | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.bz2 | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.bz2 | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.bz2 | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.bz2 | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/tar.bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/tar.zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.gz | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.xz | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.xz | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.xz | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.xz | archive/tar.zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.xz | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.zst | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.zst | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.zst | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.zst | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/tar.zst | archive/zip | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/xz | archive/bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/xz | archive/gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/xz | archive/zst | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zip | archive/7z | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zip | archive/tar | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zip | archive/tar.bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zip | archive/tar.gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zip | archive/tar.xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zst | archive/bz2 | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zst | archive/gz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| archive/zst | archive/xz | implemented | Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz |
| audio/aac | audio/flac | planned | FFmpeg / FFprobe |
| audio/aac | audio/m4a | planned | FFmpeg / FFprobe |
| audio/aac | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/aac | audio/ogg | planned | FFmpeg / FFprobe |
| audio/aac | audio/opus | planned | FFmpeg / FFprobe |
| audio/aac | audio/wav | planned | FFmpeg / FFprobe |
| audio/ac3 | audio/aac | planned | FFmpeg / FFprobe |
| audio/ac3 | audio/flac | planned | FFmpeg / FFprobe |
| audio/ac3 | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/ac3 | audio/wav | planned | FFmpeg / FFprobe |
| audio/aiff | audio/alac | planned | FFmpeg / FFprobe |
| audio/aiff | audio/flac | planned | FFmpeg / FFprobe |
| audio/aiff | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/aiff | audio/ogg | planned | FFmpeg / FFprobe |
| audio/aiff | audio/wav | implemented | Rust std: PCM WAV / AIFF |
| audio/alac | audio/aac | planned | FFmpeg / FFprobe |
| audio/alac | audio/aiff | planned | FFmpeg / FFprobe |
| audio/alac | audio/flac | planned | FFmpeg / FFprobe |
| audio/alac | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/alac | audio/wav | planned | FFmpeg / FFprobe |
| audio/amr | audio/aac | planned | FFmpeg / FFprobe |
| audio/amr | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/amr | audio/ogg | planned | FFmpeg / FFprobe |
| audio/amr | audio/wav | planned | FFmpeg / FFprobe |
| audio/ape | audio/flac | planned | FFmpeg / FFprobe |
| audio/ape | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/ape | audio/ogg | planned | FFmpeg / FFprobe |
| audio/ape | audio/wav | planned | FFmpeg / FFprobe |
| audio/dts | audio/aac | planned | FFmpeg / FFprobe |
| audio/dts | audio/flac | planned | FFmpeg / FFprobe |
| audio/dts | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/dts | audio/wav | planned | FFmpeg / FFprobe |
| audio/flac | audio/aac | planned | FFmpeg / FFprobe |
| audio/flac | audio/aiff | planned | FFmpeg / FFprobe |
| audio/flac | audio/alac | planned | FFmpeg / FFprobe |
| audio/flac | audio/m4a | planned | FFmpeg / FFprobe |
| audio/flac | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/flac | audio/ogg | planned | FFmpeg / FFprobe |
| audio/flac | audio/opus | planned | FFmpeg / FFprobe |
| audio/flac | audio/wav | planned | FFmpeg / FFprobe |
| audio/m4a | audio/aac | planned | FFmpeg / FFprobe |
| audio/m4a | audio/flac | planned | FFmpeg / FFprobe |
| audio/m4a | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/m4a | audio/ogg | planned | FFmpeg / FFprobe |
| audio/m4a | audio/opus | planned | FFmpeg / FFprobe |
| audio/m4a | audio/wav | planned | FFmpeg / FFprobe |
| audio/midi | audio/flac | planned | нужен FFmpeg/FFprobe; MIDI требует FluidSynth и SoundFont |
| audio/midi | audio/mp3 | planned | нужен FFmpeg/FFprobe; MIDI требует FluidSynth и SoundFont |
| audio/midi | audio/ogg | planned | нужен FFmpeg/FFprobe; MIDI требует FluidSynth и SoundFont |
| audio/midi | audio/wav | planned | нужен FFmpeg/FFprobe; MIDI требует FluidSynth и SoundFont |
| audio/mka | audio/aac | planned | FFmpeg / FFprobe |
| audio/mka | audio/flac | planned | FFmpeg / FFprobe |
| audio/mka | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/mka | audio/opus | planned | FFmpeg / FFprobe |
| audio/mka | audio/wav | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/aac | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/aiff | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/flac | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/m4a | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/ogg | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/opus | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/wav | planned | FFmpeg / FFprobe |
| audio/mp3 | audio/wma | planned | FFmpeg / FFprobe |
| audio/ogg | audio/aac | planned | FFmpeg / FFprobe |
| audio/ogg | audio/flac | planned | FFmpeg / FFprobe |
| audio/ogg | audio/m4a | planned | FFmpeg / FFprobe |
| audio/ogg | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/ogg | audio/opus | planned | FFmpeg / FFprobe |
| audio/ogg | audio/wav | planned | FFmpeg / FFprobe |
| audio/opus | audio/aac | planned | FFmpeg / FFprobe |
| audio/opus | audio/flac | planned | FFmpeg / FFprobe |
| audio/opus | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/opus | audio/ogg | planned | FFmpeg / FFprobe |
| audio/opus | audio/wav | planned | FFmpeg / FFprobe |
| audio/wav | audio/aac | planned | FFmpeg / FFprobe |
| audio/wav | audio/aiff | implemented | Rust std: PCM WAV / AIFF |
| audio/wav | audio/alac | planned | FFmpeg / FFprobe |
| audio/wav | audio/flac | planned | FFmpeg / FFprobe |
| audio/wav | audio/m4a | planned | FFmpeg / FFprobe |
| audio/wav | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/wav | audio/ogg | planned | FFmpeg / FFprobe |
| audio/wav | audio/opus | planned | FFmpeg / FFprobe |
| audio/wav | audio/wma | planned | FFmpeg / FFprobe |
| audio/wma | audio/aac | planned | FFmpeg / FFprobe |
| audio/wma | audio/flac | planned | FFmpeg / FFprobe |
| audio/wma | audio/mp3 | planned | FFmpeg / FFprobe |
| audio/wma | audio/ogg | planned | FFmpeg / FFprobe |
| audio/wma | audio/wav | planned | FFmpeg / FFprobe |
| data/avro | data/csv | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/avro | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/avro | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/bson | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/bson | data/msgpack | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/bson | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/cbor | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/cbor | data/msgpack | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/cbor | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/csv | data/avro | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/csv | data/json | implemented | Rust std: данные |
| data/csv | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/csv | data/tsv | implemented | Rust std: данные |
| data/csv | data/xml | implemented | Rust std: данные |
| data/csv | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/csv | document/html | implemented | Rust std: данные |
| data/csv | sheet/ods | planned | LibreOffice / Pandoc |
| data/csv | sheet/xls | planned | LibreOffice / Pandoc |
| data/csv | sheet/xlsx | implemented | calamine / rust_xlsxwriter |
| data/feather | data/csv | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/feather | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/feather | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/ini | data/json | implemented | Rust std: данные |
| data/ini | data/toml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/ini | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/json | data/cbor | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/json | data/csv | implemented | Rust std: данные |
| data/json | data/jsonl | implemented | Rust std: данные |
| data/json | data/msgpack | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/json | data/toml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/json | data/xml | implemented | Rust std: данные |
| data/json | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/jsonl | data/csv | implemented | Rust std: данные |
| data/jsonl | data/json | implemented | Rust std: данные |
| data/jsonl | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/jsonl | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/msgpack | data/cbor | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/msgpack | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/msgpack | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/orc | data/csv | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/orc | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/orc | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/parquet | data/avro | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/parquet | data/csv | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/parquet | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/parquet | data/jsonl | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/parquet | data/orc | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/sqlite | data/csv | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/sqlite | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/sqlite | data/sql | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/sqlite | sheet/xlsx | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/toml | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/toml | data/xml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/toml | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/tsv | data/csv | implemented | Rust std: данные |
| data/tsv | data/json | implemented | Rust std: данные |
| data/tsv | data/parquet | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/tsv | data/xml | implemented | Rust std: данные |
| data/tsv | document/html | implemented | Rust std: данные |
| data/tsv | sheet/xlsx | implemented | calamine / rust_xlsxwriter |
| data/xml | data/csv | implemented | Rust std: данные |
| data/xml | data/json | implemented | Rust std: данные |
| data/xml | data/toml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/xml | data/yaml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/yaml | data/json | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/yaml | data/toml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| data/yaml | data/xml | planned | нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite |
| disk/bin/cue | disk/img | planned | нужен QEMU или специализированный инструмент для образов |
| disk/bin/cue | disk/iso | planned | нужен QEMU или специализированный инструмент для образов |
| disk/dmg | disk/img | planned | нужен QEMU или специализированный инструмент для образов |
| disk/dmg | disk/iso | planned | нужен QEMU или специализированный инструмент для образов |
| disk/dmg | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/iso | archive/zip | planned | нужен QEMU или специализированный инструмент для образов |
| disk/iso | disk/bin/cue | planned | нужен QEMU или специализированный инструмент для образов |
| disk/iso | disk/udf | planned | нужен QEMU или специализированный инструмент для образов |
| disk/mdf/mds | disk/bin/cue | planned | нужен QEMU или специализированный инструмент для образов |
| disk/mdf/mds | disk/iso | planned | нужен QEMU или специализированный инструмент для образов |
| disk/nrg | disk/iso | planned | нужен QEMU или специализированный инструмент для образов |
| disk/qcow2 | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/qcow2 | disk/vdi | planned | нужен QEMU или специализированный инструмент для образов |
| disk/qcow2 | disk/vhd | planned | нужен QEMU или специализированный инструмент для образов |
| disk/qcow2 | disk/vhdx | planned | нужен QEMU или специализированный инструмент для образов |
| disk/qcow2 | disk/vmdk | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vdi | disk/qcow2 | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vdi | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vdi | disk/vhd | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vdi | disk/vhdx | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vdi | disk/vmdk | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhd | disk/qcow2 | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhd | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhd | disk/vdi | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhd | disk/vhdx | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhd | disk/vmdk | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhdx | disk/qcow2 | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhdx | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhdx | disk/vdi | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhdx | disk/vhd | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vhdx | disk/vmdk | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vmdk | disk/qcow2 | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vmdk | disk/raw | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vmdk | disk/vdi | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vmdk | disk/vhd | planned | нужен QEMU или специализированный инструмент для образов |
| disk/vmdk | disk/vhdx | planned | нужен QEMU или специализированный инструмент для образов |
| document/doc | document/docx | planned | LibreOffice / Pandoc |
| document/doc | document/html | planned | LibreOffice / Pandoc |
| document/doc | document/odt | planned | LibreOffice / Pandoc |
| document/doc | document/pdf | planned | LibreOffice / Pandoc |
| document/doc | document/rtf | planned | LibreOffice / Pandoc |
| document/doc | document/txt | planned | LibreOffice / Pandoc |
| document/docx | document/doc | planned | LibreOffice / Pandoc |
| document/docx | document/html | planned | LibreOffice / Pandoc |
| document/docx | document/md | planned | LibreOffice / Pandoc |
| document/docx | document/odt | planned | LibreOffice / Pandoc |
| document/docx | document/pdf | planned | LibreOffice / Pandoc |
| document/docx | document/rtf | planned | LibreOffice / Pandoc |
| document/docx | document/txt | planned | LibreOffice / Pandoc |
| document/docx | ebook/epub | planned | LibreOffice / Pandoc |
| document/html | document/docx | planned | LibreOffice / Pandoc |
| document/html | document/md | planned | LibreOffice / Pandoc |
| document/html | document/odt | planned | LibreOffice / Pandoc |
| document/html | document/pdf | planned | LibreOffice / Pandoc |
| document/html | document/txt | planned | LibreOffice / Pandoc |
| document/html | ebook/epub | planned | LibreOffice / Pandoc |
| document/md | document/docx | planned | LibreOffice / Pandoc |
| document/md | document/html | planned | LibreOffice / Pandoc |
| document/md | document/odt | planned | LibreOffice / Pandoc |
| document/md | document/pdf | planned | LibreOffice / Pandoc |
| document/md | document/rtf | planned | LibreOffice / Pandoc |
| document/md | document/txt | planned | LibreOffice / Pandoc |
| document/md | ebook/epub | planned | LibreOffice / Pandoc |
| document/odt | document/doc | planned | LibreOffice / Pandoc |
| document/odt | document/docx | planned | LibreOffice / Pandoc |
| document/odt | document/html | planned | LibreOffice / Pandoc |
| document/odt | document/md | planned | LibreOffice / Pandoc |
| document/odt | document/pdf | planned | LibreOffice / Pandoc |
| document/odt | document/rtf | planned | LibreOffice / Pandoc |
| document/odt | document/txt | planned | LibreOffice / Pandoc |
| document/oxps | document/pdf | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/oxps | document/xps | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/oxps | image/jpg | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/oxps | image/png | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pages | document/docx | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pages | document/pdf | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pages | document/txt | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | document/docx | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | document/html | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | document/md | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | document/txt | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | ebook/epub | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | image/jpg | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | image/png | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | image/svg | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/pdf | image/tiff | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/rtf | document/doc | planned | LibreOffice / Pandoc |
| document/rtf | document/docx | planned | LibreOffice / Pandoc |
| document/rtf | document/html | planned | LibreOffice / Pandoc |
| document/rtf | document/odt | planned | LibreOffice / Pandoc |
| document/rtf | document/pdf | planned | LibreOffice / Pandoc |
| document/rtf | document/txt | planned | LibreOffice / Pandoc |
| document/tex | document/docx | planned | LibreOffice / Pandoc |
| document/tex | document/html | planned | LibreOffice / Pandoc |
| document/tex | document/md | planned | LibreOffice / Pandoc |
| document/tex | document/pdf | planned | LibreOffice / Pandoc |
| document/txt | document/docx | planned | LibreOffice / Pandoc |
| document/txt | document/html | implemented | Rust std: текст |
| document/txt | document/odt | planned | LibreOffice / Pandoc |
| document/txt | document/pdf | planned | LibreOffice / Pandoc |
| document/txt | document/rtf | implemented | Rust std: текст |
| document/txt | ebook/epub | planned | LibreOffice / Pandoc |
| document/wps | document/docx | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/wps | document/pdf | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/wps | document/rtf | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/wps | document/txt | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/xps | document/pdf | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/xps | image/jpg | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/xps | image/png | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| document/xps | image/tiff | planned | нужен Pandoc/LibreOffice/PDF/OCR backend |
| ebook/azw | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw | ebook/azw3 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw3 | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw3 | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw3 | ebook/fb2 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/azw3 | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbr | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbr | ebook/cbz | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbr | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbr | image/jpg | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbr | image/png | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbz | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbz | ebook/cbr | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbz | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbz | image/jpg | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/cbz | image/png | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/chm | document/html | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/chm | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/chm | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/chm | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/djvu | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/djvu | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/djvu | image/jpg | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/djvu | image/png | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/djvu | image/tiff | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | document/docx | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | document/html | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | ebook/azw3 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | ebook/fb2 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/epub | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | document/html | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | ebook/azw3 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/fb2 | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lit | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lit | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lit | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lit | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lrf | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lrf | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lrf | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/lrf | ebook/mobi | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/mobi | document/pdf | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/mobi | document/txt | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/mobi | ebook/azw3 | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/mobi | ebook/epub | planned | нужен Calibre/профильный backend, без обхода DRM |
| ebook/mobi | ebook/fb2 | planned | нужен Calibre/профильный backend, без обхода DRM |
| font/bdf | font/pcf | planned | нужен FontTools и подходящий энкодер контуров |
| font/bdf | font/psf | planned | нужен FontTools и подходящий энкодер контуров |
| font/eot | font/ttf | planned | нужен FontTools и подходящий энкодер контуров |
| font/eot | font/woff | planned | нужен FontTools и подходящий энкодер контуров |
| font/eot | font/woff2 | planned | нужен FontTools и подходящий энкодер контуров |
| font/otf | font/ttf | planned | нужен FontTools и подходящий энкодер контуров |
| font/otf | font/woff | planned | нужен FontTools и подходящий энкодер контуров |
| font/otf | font/woff2 | planned | нужен FontTools и подходящий энкодер контуров |
| font/pcf | font/bdf | planned | нужен FontTools и подходящий энкодер контуров |
| font/ttf | font/eot | planned | нужен FontTools и подходящий энкодер контуров |
| font/ttf | font/otf | planned | нужен FontTools и подходящий энкодер контуров |
| font/ttf | font/woff | planned | нужен FontTools и подходящий энкодер контуров |
| font/ttf | font/woff2 | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff | font/otf | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff | font/ttf | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff | font/woff2 | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff2 | font/otf | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff2 | font/ttf | planned | нужен FontTools и подходящий энкодер контуров |
| font/woff2 | font/woff | planned | нужен FontTools и подходящий энкодер контуров |
| geo/geojson | geo/gpkg | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geojson | geo/gpx | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geojson | geo/kml | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geojson | geo/shp | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geotiff | geo/gpkg | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geotiff | image/jpg | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geotiff | image/png | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/geotiff | image/tiff | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/gpx | data/csv | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/gpx | geo/geojson | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/gpx | geo/kml | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/gpx | geo/kmz | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kml | geo/geojson | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kml | geo/gpx | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kml | geo/kmz | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kml | geo/shp | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kmz | geo/geojson | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kmz | geo/gpx | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/kmz | geo/kml | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/shp | geo/geojson | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/shp | geo/gpkg | planned | нужен GDAL с проверкой CRS и типа слоёв |
| geo/shp | geo/kml | planned | нужен GDAL с проверкой CRS и типа слоёв |
| image/apng | image/gif | planned | FFmpeg / FFprobe |
| image/apng | image/png | planned | FFmpeg / FFprobe |
| image/apng | image/webp | planned | FFmpeg / FFprobe |
| image/apng | video/mp4 | planned | FFmpeg / FFprobe |
| image/apng | video/webm | planned | FFmpeg / FFprobe |
| image/arw | image/dng | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/arw | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/arw | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/arw | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/avif | image/bmp | planned | FFmpeg / FFprobe |
| image/avif | image/jpg | planned | FFmpeg / FFprobe |
| image/avif | image/png | planned | FFmpeg / FFprobe |
| image/avif | image/tiff | planned | FFmpeg / FFprobe |
| image/avif | image/webp | planned | FFmpeg / FFprobe |
| image/bmp | image/gif | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/ico | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/png | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/tga | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/tiff | implemented | Windows Imaging Component + Rust std |
| image/bmp | image/webp | implemented | image (Rust) |
| image/cr2 | image/dng | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/cr2 | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/cr2 | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/cr2 | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/dds | image/bmp | implemented | image (Rust) |
| image/dds | image/jpg | implemented | image (Rust) |
| image/dds | image/png | implemented | image (Rust) |
| image/dds | image/tga | implemented | image (Rust) |
| image/dng | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/dng | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/dng | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/eps | document/pdf | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/eps | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/eps | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/eps | image/svg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/exr | image/hdr | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/exr | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/exr | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/exr | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/gif | image/apng | planned | FFmpeg / FFprobe |
| image/gif | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/gif | image/png | implemented | Windows Imaging Component + Rust std |
| image/gif | image/webp | implemented | image (Rust) |
| image/gif | video/avi | planned | FFmpeg / FFprobe |
| image/gif | video/mp4 | planned | FFmpeg / FFprobe |
| image/gif | video/webm | planned | FFmpeg / FFprobe |
| image/hdr | image/exr | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/hdr | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/hdr | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/hdr | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/heic | document/pdf | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/heic | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/heic | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/heic | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/heic | image/webp | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/ico | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/ico | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/ico | image/png | implemented | Windows Imaging Component + Rust std |
| image/ico | image/webp | implemented | image (Rust) |
| image/jpg | document/pdf | planned | LibreOffice / Pandoc |
| image/jpg | image/avif | planned | FFmpeg / FFprobe |
| image/jpg | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/gif | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/heic | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/jpg | image/ico | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/png | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/tga | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/tiff | implemented | Windows Imaging Component + Rust std |
| image/jpg | image/webp | implemented | image (Rust) |
| image/jxl | image/avif | planned | FFmpeg / FFprobe |
| image/jxl | image/jpg | planned | FFmpeg / FFprobe |
| image/jxl | image/png | planned | FFmpeg / FFprobe |
| image/jxl | image/tiff | planned | FFmpeg / FFprobe |
| image/jxl | image/webp | planned | FFmpeg / FFprobe |
| image/nef | image/dng | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/nef | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/nef | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/nef | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/png | document/pdf | planned | LibreOffice / Pandoc |
| image/png | image/avif | planned | FFmpeg / FFprobe |
| image/png | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/png | image/gif | implemented | Windows Imaging Component + Rust std |
| image/png | image/heic | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/png | image/ico | implemented | Windows Imaging Component + Rust std |
| image/png | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/png | image/tga | implemented | Windows Imaging Component + Rust std |
| image/png | image/tiff | implemented | Windows Imaging Component + Rust std |
| image/png | image/webp | implemented | image (Rust) |
| image/ppm | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/ppm | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/ppm | image/png | implemented | Windows Imaging Component + Rust std |
| image/ppm | image/tiff | implemented | Windows Imaging Component + Rust std |
| image/psd | document/pdf | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/psd | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/psd | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/psd | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/psd | image/webp | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/raw | image/dng | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/raw | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/raw | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/raw | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | document/pdf | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/bmp | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/eps | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/ico | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/svg | image/webp | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/tga | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/tga | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/tga | image/png | implemented | Windows Imaging Component + Rust std |
| image/tga | image/webp | implemented | image (Rust) |
| image/tiff | document/pdf | planned | LibreOffice / Pandoc |
| image/tiff | image/bmp | implemented | Windows Imaging Component + Rust std |
| image/tiff | image/jpg | implemented | Windows Imaging Component + Rust std |
| image/tiff | image/png | implemented | Windows Imaging Component + Rust std |
| image/tiff | image/webp | implemented | image (Rust) |
| image/webp | document/pdf | planned | LibreOffice / Pandoc |
| image/webp | image/avif | planned | FFmpeg / FFprobe |
| image/webp | image/bmp | implemented | image (Rust) |
| image/webp | image/gif | implemented | image (Rust) |
| image/webp | image/ico | implemented | image (Rust) |
| image/webp | image/jpg | implemented | image (Rust) |
| image/webp | image/png | implemented | image (Rust) |
| image/webp | image/tiff | implemented | image (Rust) |
| image/xcf | image/jpg | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/xcf | image/png | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/xcf | image/psd | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/xcf | image/tiff | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| image/xcf | image/webp | planned | нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена |
| model/3ds | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3ds | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3ds | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3ds | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3mf | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3mf | model/ply | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/3mf | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/ply | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/blend | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/dae | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/dae | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/dae | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/dae | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/dae | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/fbx | model/dae | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/fbx | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/fbx | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/fbx | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/fbx | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/glb | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/glb | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/glb | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/glb | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/gltf | model/dae | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/gltf | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/gltf | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/gltf | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/gltf | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/iges | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/iges | model/step | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/iges | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/3ds | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/dae | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/fbx | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/ply | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/obj | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/ply | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/ply | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/ply | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/ply | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/step | model/brep | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/step | model/iges | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/step | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/step | model/stl | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/stl | model/3mf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/stl | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/stl | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/stl | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/stl | model/ply | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usd | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usd | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usd | model/usda | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usd | model/usdc | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usd | model/usdz | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usdz | model/glb | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usdz | model/gltf | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usdz | model/obj | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usdz | model/usd | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| model/usdz | model/usda | planned | нужен Assimp/Blender/Open CASCADE или USD SDK |
| presentation/key | document/pdf | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/key | image/jpg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/key | image/png | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/key | presentation/pptx | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/key | video/mp4 | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/odp | document/pdf | planned | LibreOffice / Pandoc |
| presentation/odp | image/jpg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/odp | image/png | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/odp | presentation/ppt | planned | LibreOffice / Pandoc |
| presentation/odp | presentation/pptx | planned | LibreOffice / Pandoc |
| presentation/pps | document/pdf | planned | LibreOffice / Pandoc |
| presentation/pps | presentation/ppt | planned | LibreOffice / Pandoc |
| presentation/pps | presentation/pptx | planned | LibreOffice / Pandoc |
| presentation/ppsx | document/pdf | planned | LibreOffice / Pandoc |
| presentation/ppsx | image/jpg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/ppsx | image/png | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/ppsx | presentation/pptx | planned | LibreOffice / Pandoc |
| presentation/ppt | document/pdf | planned | LibreOffice / Pandoc |
| presentation/ppt | image/jpg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/ppt | image/png | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/ppt | presentation/odp | planned | LibreOffice / Pandoc |
| presentation/ppt | presentation/pptx | planned | LibreOffice / Pandoc |
| presentation/pptx | document/pdf | planned | LibreOffice / Pandoc |
| presentation/pptx | image/jpg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/pptx | image/png | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/pptx | image/svg | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| presentation/pptx | presentation/odp | planned | LibreOffice / Pandoc |
| presentation/pptx | presentation/ppt | planned | LibreOffice / Pandoc |
| presentation/pptx | video/mp4 | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/numbers | data/csv | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/numbers | document/pdf | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/numbers | sheet/xlsx | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/ods | data/csv | implemented | calamine / rust_xlsxwriter |
| sheet/ods | data/tsv | implemented | calamine / rust_xlsxwriter |
| sheet/ods | document/html | implemented | calamine / rust_xlsxwriter |
| sheet/ods | document/pdf | planned | LibreOffice / Pandoc |
| sheet/ods | sheet/xls | planned | LibreOffice / Pandoc |
| sheet/ods | sheet/xlsx | planned | LibreOffice / Pandoc |
| sheet/xls | data/csv | implemented | calamine / rust_xlsxwriter |
| sheet/xls | data/json | implemented | calamine / rust_xlsxwriter |
| sheet/xls | data/tsv | implemented | calamine / rust_xlsxwriter |
| sheet/xls | document/html | implemented | calamine / rust_xlsxwriter |
| sheet/xls | document/pdf | planned | LibreOffice / Pandoc |
| sheet/xls | sheet/ods | planned | LibreOffice / Pandoc |
| sheet/xls | sheet/xlsx | planned | LibreOffice / Pandoc |
| sheet/xlsb | data/csv | implemented | calamine / rust_xlsxwriter |
| sheet/xlsb | document/pdf | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/xlsb | sheet/xls | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/xlsb | sheet/xlsx | planned | нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга |
| sheet/xlsm | data/csv | implemented | calamine / rust_xlsxwriter |
| sheet/xlsm | document/pdf | planned | LibreOffice / Pandoc |
| sheet/xlsm | sheet/ods | planned | LibreOffice / Pandoc |
| sheet/xlsm | sheet/xls | planned | LibreOffice / Pandoc |
| sheet/xlsm | sheet/xlsx | planned | LibreOffice / Pandoc |
| sheet/xlsx | data/csv | implemented | calamine / rust_xlsxwriter |
| sheet/xlsx | data/json | implemented | calamine / rust_xlsxwriter |
| sheet/xlsx | data/tsv | implemented | calamine / rust_xlsxwriter |
| sheet/xlsx | data/xml | implemented | calamine / rust_xlsxwriter |
| sheet/xlsx | document/html | implemented | calamine / rust_xlsxwriter |
| sheet/xlsx | document/pdf | planned | LibreOffice / Pandoc |
| sheet/xlsx | sheet/ods | planned | LibreOffice / Pandoc |
| sheet/xlsx | sheet/xls | planned | LibreOffice / Pandoc |
| subtitle/ass | document/txt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ass | subtitle/srt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ass | subtitle/ssa | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ass | subtitle/vtt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/lrc | document/txt | implemented | Rust std: субтитры |
| subtitle/lrc | subtitle/srt | implemented | Rust std: субтитры |
| subtitle/lrc | subtitle/vtt | implemented | Rust std: субтитры |
| subtitle/srt | document/txt | implemented | Rust std: субтитры |
| subtitle/srt | subtitle/ass | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/srt | subtitle/ssa | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/srt | subtitle/sub | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/srt | subtitle/ttml | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/srt | subtitle/vtt | implemented | Rust std: субтитры |
| subtitle/ssa | document/txt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ssa | subtitle/ass | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ssa | subtitle/srt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ssa | subtitle/vtt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/sub | subtitle/ass | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/sub | subtitle/srt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/sub | subtitle/vtt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ttml | subtitle/ass | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ttml | subtitle/srt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/ttml | subtitle/vtt | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/vtt | document/txt | implemented | Rust std: субтитры |
| subtitle/vtt | subtitle/ass | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/vtt | subtitle/srt | implemented | Rust std: субтитры |
| subtitle/vtt | subtitle/ssa | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| subtitle/vtt | subtitle/ttml | planned | нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR |
| video/3gp | video/avi | planned | FFmpeg / FFprobe |
| video/3gp | video/mkv | planned | FFmpeg / FFprobe |
| video/3gp | video/mov | planned | FFmpeg / FFprobe |
| video/3gp | video/mp4 | planned | FFmpeg / FFprobe |
| video/3gp | video/webm | planned | FFmpeg / FFprobe |
| video/asf | video/avi | planned | FFmpeg / FFprobe |
| video/asf | video/mkv | planned | FFmpeg / FFprobe |
| video/asf | video/mp4 | planned | FFmpeg / FFprobe |
| video/asf | video/wmv | planned | FFmpeg / FFprobe |
| video/avi | audio/aac | planned | FFmpeg / FFprobe |
| video/avi | audio/flac | planned | FFmpeg / FFprobe |
| video/avi | audio/mp3 | planned | FFmpeg / FFprobe |
| video/avi | audio/wav | planned | FFmpeg / FFprobe |
| video/avi | image/gif | planned | FFmpeg / FFprobe |
| video/avi | image/jpg | planned | FFmpeg / FFprobe |
| video/avi | image/png | planned | FFmpeg / FFprobe |
| video/avi | video/flv | planned | FFmpeg / FFprobe |
| video/avi | video/mkv | planned | FFmpeg / FFprobe |
| video/avi | video/mov | planned | FFmpeg / FFprobe |
| video/avi | video/mp4 | planned | FFmpeg / FFprobe |
| video/avi | video/mpeg | planned | FFmpeg / FFprobe |
| video/avi | video/webm | planned | FFmpeg / FFprobe |
| video/avi | video/wmv | planned | FFmpeg / FFprobe |
| video/f4v | video/avi | planned | FFmpeg / FFprobe |
| video/f4v | video/mkv | planned | FFmpeg / FFprobe |
| video/f4v | video/mp4 | planned | FFmpeg / FFprobe |
| video/f4v | video/webm | planned | FFmpeg / FFprobe |
| video/flv | audio/aac | planned | FFmpeg / FFprobe |
| video/flv | audio/mp3 | planned | FFmpeg / FFprobe |
| video/flv | audio/wav | planned | FFmpeg / FFprobe |
| video/flv | image/jpg | planned | FFmpeg / FFprobe |
| video/flv | image/png | planned | FFmpeg / FFprobe |
| video/flv | video/avi | planned | FFmpeg / FFprobe |
| video/flv | video/mkv | planned | FFmpeg / FFprobe |
| video/flv | video/mov | planned | FFmpeg / FFprobe |
| video/flv | video/mp4 | planned | FFmpeg / FFprobe |
| video/flv | video/webm | planned | FFmpeg / FFprobe |
| video/m4v | video/avi | planned | FFmpeg / FFprobe |
| video/m4v | video/mkv | planned | FFmpeg / FFprobe |
| video/m4v | video/mov | planned | FFmpeg / FFprobe |
| video/m4v | video/mp4 | planned | FFmpeg / FFprobe |
| video/m4v | video/webm | planned | FFmpeg / FFprobe |
| video/mkv | audio/aac | planned | FFmpeg / FFprobe |
| video/mkv | audio/flac | planned | FFmpeg / FFprobe |
| video/mkv | audio/mp3 | planned | FFmpeg / FFprobe |
| video/mkv | audio/ogg | planned | FFmpeg / FFprobe |
| video/mkv | audio/opus | planned | FFmpeg / FFprobe |
| video/mkv | audio/wav | planned | FFmpeg / FFprobe |
| video/mkv | image/gif | planned | FFmpeg / FFprobe |
| video/mkv | image/jpg | planned | FFmpeg / FFprobe |
| video/mkv | image/png | planned | FFmpeg / FFprobe |
| video/mkv | video/avi | planned | FFmpeg / FFprobe |
| video/mkv | video/flv | planned | FFmpeg / FFprobe |
| video/mkv | video/mov | planned | FFmpeg / FFprobe |
| video/mkv | video/mp4 | planned | FFmpeg / FFprobe |
| video/mkv | video/mpeg | planned | FFmpeg / FFprobe |
| video/mkv | video/webm | planned | FFmpeg / FFprobe |
| video/mkv | video/wmv | planned | FFmpeg / FFprobe |
| video/mov | audio/aac | planned | FFmpeg / FFprobe |
| video/mov | audio/flac | planned | FFmpeg / FFprobe |
| video/mov | audio/mp3 | planned | FFmpeg / FFprobe |
| video/mov | audio/wav | planned | FFmpeg / FFprobe |
| video/mov | image/gif | planned | FFmpeg / FFprobe |
| video/mov | image/jpg | planned | FFmpeg / FFprobe |
| video/mov | image/png | planned | FFmpeg / FFprobe |
| video/mov | video/avi | planned | FFmpeg / FFprobe |
| video/mov | video/mkv | planned | FFmpeg / FFprobe |
| video/mov | video/mp4 | planned | FFmpeg / FFprobe |
| video/mov | video/webm | planned | FFmpeg / FFprobe |
| video/mov | video/wmv | planned | FFmpeg / FFprobe |
| video/mp4 | audio/aac | planned | FFmpeg / FFprobe |
| video/mp4 | audio/flac | planned | FFmpeg / FFprobe |
| video/mp4 | audio/mp3 | planned | FFmpeg / FFprobe |
| video/mp4 | audio/ogg | planned | FFmpeg / FFprobe |
| video/mp4 | audio/opus | planned | FFmpeg / FFprobe |
| video/mp4 | audio/wav | planned | FFmpeg / FFprobe |
| video/mp4 | image/gif | planned | FFmpeg / FFprobe |
| video/mp4 | image/jpg | planned | FFmpeg / FFprobe |
| video/mp4 | image/png | planned | FFmpeg / FFprobe |
| video/mp4 | video/avi | planned | FFmpeg / FFprobe |
| video/mp4 | video/flv | planned | FFmpeg / FFprobe |
| video/mp4 | video/mkv | planned | FFmpeg / FFprobe |
| video/mp4 | video/mov | planned | FFmpeg / FFprobe |
| video/mp4 | video/mpeg | planned | FFmpeg / FFprobe |
| video/mp4 | video/ts | planned | FFmpeg / FFprobe |
| video/mp4 | video/webm | planned | FFmpeg / FFprobe |
| video/mp4 | video/wmv | planned | FFmpeg / FFprobe |
| video/mpeg | video/avi | planned | FFmpeg / FFprobe |
| video/mpeg | video/mkv | planned | FFmpeg / FFprobe |
| video/mpeg | video/mov | planned | FFmpeg / FFprobe |
| video/mpeg | video/mp4 | planned | FFmpeg / FFprobe |
| video/mpeg | video/webm | planned | FFmpeg / FFprobe |
| video/mts | video/avi | planned | FFmpeg / FFprobe |
| video/mts | video/mkv | planned | FFmpeg / FFprobe |
| video/mts | video/mov | planned | FFmpeg / FFprobe |
| video/mts | video/mp4 | planned | FFmpeg / FFprobe |
| video/ogv | video/avi | planned | FFmpeg / FFprobe |
| video/ogv | video/mkv | planned | FFmpeg / FFprobe |
| video/ogv | video/mp4 | planned | FFmpeg / FFprobe |
| video/ogv | video/webm | planned | FFmpeg / FFprobe |
| video/rm | video/avi | planned | FFmpeg / FFprobe |
| video/rm | video/mkv | planned | FFmpeg / FFprobe |
| video/rm | video/mp4 | planned | FFmpeg / FFprobe |
| video/rm | video/webm | planned | FFmpeg / FFprobe |
| video/ts | video/avi | planned | FFmpeg / FFprobe |
| video/ts | video/mkv | planned | FFmpeg / FFprobe |
| video/ts | video/mov | planned | FFmpeg / FFprobe |
| video/ts | video/mp4 | planned | FFmpeg / FFprobe |
| video/vob | video/avi | planned | FFmpeg / FFprobe |
| video/vob | video/mkv | planned | FFmpeg / FFprobe |
| video/vob | video/mp4 | planned | FFmpeg / FFprobe |
| video/vob | video/mpeg | planned | FFmpeg / FFprobe |
| video/webm | audio/mp3 | planned | FFmpeg / FFprobe |
| video/webm | audio/ogg | planned | FFmpeg / FFprobe |
| video/webm | audio/opus | planned | FFmpeg / FFprobe |
| video/webm | audio/wav | planned | FFmpeg / FFprobe |
| video/webm | image/gif | planned | FFmpeg / FFprobe |
| video/webm | image/jpg | planned | FFmpeg / FFprobe |
| video/webm | image/png | planned | FFmpeg / FFprobe |
| video/webm | video/avi | planned | FFmpeg / FFprobe |
| video/webm | video/mkv | planned | FFmpeg / FFprobe |
| video/webm | video/mov | planned | FFmpeg / FFprobe |
| video/webm | video/mp4 | planned | FFmpeg / FFprobe |
| video/wmv | audio/aac | planned | FFmpeg / FFprobe |
| video/wmv | audio/flac | planned | FFmpeg / FFprobe |
| video/wmv | audio/mp3 | planned | FFmpeg / FFprobe |
| video/wmv | audio/wav | planned | FFmpeg / FFprobe |
| video/wmv | image/jpg | planned | FFmpeg / FFprobe |
| video/wmv | image/png | planned | FFmpeg / FFprobe |
| video/wmv | video/avi | planned | FFmpeg / FFprobe |
| video/wmv | video/mkv | planned | FFmpeg / FFprobe |
| video/wmv | video/mov | planned | FFmpeg / FFprobe |
| video/wmv | video/mp4 | planned | FFmpeg / FFprobe |
| video/wmv | video/webm | planned | FFmpeg / FFprobe |
