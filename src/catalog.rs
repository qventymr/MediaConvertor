//! The supplied conversion table is the single source of candidate pairs.

use std::{collections::BTreeMap, path::Path, sync::OnceLock};

use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Backend {
    Data,
    Subtitles,
    Text,
    Imaging,
    Pcm,
    Images,
    Media,
    Archives,
    Sheets,
    Documents,
}

impl Backend {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Data => "Rust std: данные",
            Self::Subtitles => "Rust std: субтитры",
            Self::Text => "Rust std: текст",
            Self::Imaging => "Windows Imaging Component + Rust std",
            Self::Pcm => "Rust std: PCM WAV / AIFF",
            Self::Images => "image (Rust)",
            Self::Media => "FFmpeg / FFprobe",
            Self::Archives => "Rust: zip / tar / flate2 / bzip2 / lzma / zstd / sevenz",
            Self::Sheets => "calamine / rust_xlsxwriter",
            Self::Documents => "LibreOffice / Pandoc",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct FormatId {
    pub(crate) category: &'static str,
    pub(crate) name: String,
}

impl FormatId {
    pub(crate) fn key(&self) -> String {
        format!("{}/{}", self.category, self.name.to_ascii_lowercase())
    }
    pub(crate) fn extension(&self) -> String {
        if self.name == "ALAC" {
            "m4a".into()
        } else {
            self.name.to_ascii_lowercase()
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ConversionSpec {
    pub(crate) source: FormatId,
    pub(crate) target: FormatId,
    pub(crate) backend: Option<Backend>,
}

impl ConversionSpec {
    pub(crate) fn available(&self) -> bool {
        match self.backend {
            Some(Backend::Imaging) => cfg!(windows),
            Some(Backend::Media) => {
                crate::external::tool("ffmpeg/ffmpeg.exe").is_some()
                    && crate::external::tool("ffmpeg/ffprobe.exe").is_some()
            }
            Some(Backend::Documents) => {
                crate::documents::available(&self.source.name, &self.target.name)
            }
            Some(_) => true,
            None => false,
        }
    }
    pub(crate) fn reason(&self) -> &'static str {
        if self.backend.is_some() {
            return "реализовано; требуется полный комплект приложения";
        }
        match self.source.category {
            "image" => {
                "нужен специализированный декодер/энкодер (image/resvg/RAW/HDR); интеграция отложена"
            }
            "audio" | "video" => "нужен FFmpeg/FFprobe; MIDI требует FluidSynth и SoundFont",
            "archive" => "нужен безопасный архивный backend (zip/tar/flate2/7-Zip и др.)",
            "data" => "нужен проверенный парсер/писатель YAML/TOML/XML/бинарных данных/SQLite",
            "subtitle" => "нужен полный парсер ASS/SSA/TTML/SUB; графический SUB требует OCR",
            "document" => "нужен Pandoc/LibreOffice/PDF/OCR backend",
            "sheet" | "presentation" => {
                "нужен LibreOffice или профильная библиотека; видео слайдов требует рендеринга"
            }
            "ebook" => "нужен Calibre/профильный backend, без обхода DRM",
            "font" => "нужен FontTools и подходящий энкодер контуров",
            "model" => "нужен Assimp/Blender/Open CASCADE или USD SDK",
            "disk" => "нужен QEMU или специализированный инструмент для образов",
            "geo" => "нужен GDAL с проверкой CRS и типа слоёв",
            _ => "нужен специализированный backend",
        }
    }
    pub(crate) fn warning(&self) -> &'static str {
        match self.backend {
            Some(Backend::Imaging) => {
                "Одна страница/кадр, нумерация с 1; анимация и метаданные не сохраняются. Экспорт 8 bit/канал; EXIF-поворот/ICC не применяются. JPG/GIF: потери; фон JPG/BMP/GIF задаётся явно. ICO: до 256×256. TGA — несжатый; PNM P1–P6."
            }
            Some(Backend::Data) => {
                "UTF-8. CSV/TSV: первая строка — уникальные непустые заголовки; все ячейки — строки. JSON→таблица: только массив плоских объектов со строковыми значениями и одинаковыми полями. XML: только схема MediaConvertor, без DTD и внешних ресурсов."
            }
            Some(Backend::Subtitles) => {
                "Только текстовые UTF-8 субтитры без разметки и расширенных настроек. Форматирование не поддерживается и отклоняется. TXT теряет временные метки."
            }
            Some(Backend::Text) => {
                "TXT сохраняется как текст UTF-8. HTML — статическая страница с экранированным текстом, без запуска скриптов. RTF — только текст, без встроенных объектов."
            }
            Some(Backend::Pcm) => {
                "Только несжатый целочисленный PCM WAV/AIFF: mono/stereo, 8/16/24/32 bit, целая частота до 384 кГц. Сэмплы сохраняются; метаданные/маркеры удаляются. Float, RF64, Extensible и AIFC отклоняются."
            }
            Some(Backend::Images) => {
                "Экспорт в 8 bit/канал. WEBP — без потерь; JPG/GIF — с потерями. Для JPG/BMP/GIF прозрачность заменяется фоном. Метаданные не переносятся; по умолчанию выбран первый кадр."
            }
            Some(Backend::Media) => {
                "FFmpeg: типовые настройки перекодирования, первая подходящая дорожка. Из видео в PNG/JPG — первый кадр, в GIF — первые 10 секунд. MP3→FLAC не восстанавливает качество. ALAC сохраняется в M4A."
            }
            Some(Backend::Archives) => {
                "Архив перепаковывается. Сохраняются обычные файлы и папки; ссылки, опасные пути и защищённые архивы отклоняются. До 10000 записей и 256 МиБ распакованных данных."
            }
            Some(Backend::Sheets) => {
                "Первый лист; формулы читаются из сохранённого кэша. CSV/JSON/XML теряют оформление. CSV/TSV→XLSX: значения записываются как строки, без исполнения формул."
            }
            Some(Backend::Documents) => {
                "Возможны потери оформления. Макросы запрещены, связи не обновляются. PDF сохраняет все страницы. Используется отдельный профиль LibreOffice или sandbox Pandoc."
            }
            None => "Это направление пока недоступно; см. DOWNLOADS.md.",
        }
    }
}

pub(crate) fn all() -> &'static [ConversionSpec] {
    static SPECS: OnceLock<Vec<ConversionSpec>> = OnceLock::new();
    SPECS.get_or_init(|| parse_table(include_str!("../FILE_CONVERSIONS.md")))
}

fn canonical(label: &str, fallback: &'static str) -> FormatId {
    let cleaned = label.split(" (").next().unwrap_or(label).trim();
    let first = match cleaned {
        "BIN/CUE" | "MDF/MDS" => cleaned,
        _ => cleaned.split('/').next().unwrap_or(cleaned).trim(),
    };
    let name = match first {
        "JPEG" => "JPG",
        "HEIF" => "HEIC",
        "MPG" => "MPEG",
        "M2TS" => "MTS",
        "RMVB" => "RM",
        "HTM" => "HTML",
        "MID" => "MIDI",
        "YML" => "YAML",
        "TIF" => "TIFF",
        "CR3" => "CR2",
        "PGM" | "PBM" => "PPM",
        "AIF" => "AIFF",
        "SQLITE3" => "SQLITE",
        "BIN" | "CUE" => "BIN/CUE",
        "MDF" | "MDS" => "MDF/MDS",
        "GEOJSON" => "GEOJSON",
        _ => first,
    };
    let category = match name {
        "PNG" | "JPG" | "WEBP" | "GIF" | "APNG" | "BMP" | "ICO" | "SVG" | "TIFF" | "AVIF"
        | "HEIC" | "CR2" | "CR3" | "NEF" | "ARW" | "DNG" | "PSD" | "XCF" | "TGA" | "DDS"
        | "JXL" | "PPM" | "PGM" | "PBM" | "EXR" | "HDR" | "EPS" => "image",
        "MP3" | "WAV" | "FLAC" | "OGG" | "AAC" | "M4A" | "OPUS" | "WMA" | "AIFF" | "ALAC"
        | "AMR" | "AC3" | "DTS" | "MIDI" | "APE" | "MKA" => "audio",
        "MP4" | "MKV" | "AVI" | "MOV" | "WEBM" | "WMV" | "FLV" | "MPEG" | "M4V" | "3GP" | "TS"
        | "MTS" | "VOB" | "RM" | "OGV" | "ASF" | "F4V" => "video",
        "JSON" | "JSONL" | "YAML" | "TOML" | "XML" | "INI" | "CSV" | "TSV" | "MSGPACK" | "CBOR"
        | "BSON" | "PARQUET" | "AVRO" | "ORC" | "FEATHER" | "SQLITE" | "SQL" => "data",
        "PDF" | "DOC" | "DOCX" | "ODT" | "RTF" | "TXT" | "MD" | "HTML" | "TEX" | "XPS" | "OXPS"
        | "WPS" | "PAGES" => "document",
        "XLS" | "XLSX" | "XLSM" | "XLSB" | "ODS" | "NUMBERS" => "sheet",
        "PPT" | "PPTX" | "ODP" | "PPS" | "PPSX" | "KEY" => "presentation",
        "EPUB" | "MOBI" | "AZW" | "AZW3" | "FB2" | "DJVU" | "CBZ" | "CBR" | "CHM" | "LIT"
        | "LRF" => "ebook",
        "SRT" | "VTT" | "ASS" | "SSA" | "SUB" | "TTML" | "LRC" => "subtitle",
        "ZIP" | "RAR" | "7Z" | "TAR" | "TAR.GZ" | "TAR.BZ2" | "TAR.XZ" | "TAR.ZST" | "GZ"
        | "BZ2" | "XZ" | "ZST" | "CAB" | "CPIO" | "ARJ" | "LZH" => "archive",
        "RAW" => {
            if fallback == "disk" {
                "disk"
            } else {
                "image"
            }
        }
        _ => fallback,
    };
    FormatId {
        category,
        name: name.to_owned(),
    }
}

fn implementation(source: &FormatId, target: &FormatId) -> Option<Backend> {
    let s = source.name.as_str();
    let t = target.name.as_str();
    if source.category == "image"
        && matches!(
            s,
            "PNG" | "JPG" | "BMP" | "GIF" | "TIFF" | "ICO" | "TGA" | "PPM"
        )
        && matches!(t, "PNG" | "JPG" | "BMP" | "GIF" | "TIFF" | "ICO" | "TGA")
    {
        return Some(Backend::Imaging);
    }
    if matches!((s, t), ("WAV", "AIFF") | ("AIFF", "WAV")) {
        return Some(Backend::Pcm);
    }
    if matches!(
        (s, t),
        ("CSV", "TSV" | "JSON" | "XML" | "HTML")
            | ("TSV", "CSV" | "JSON" | "XML" | "HTML")
            | ("JSON", "JSONL" | "CSV" | "XML")
            | ("JSONL", "JSON" | "CSV")
            | ("XML", "JSON" | "CSV")
            | ("INI", "JSON")
    ) {
        return Some(Backend::Data);
    }
    if matches!(
        (s, t),
        ("SRT", "VTT" | "TXT") | ("VTT", "SRT" | "TXT") | ("LRC", "SRT" | "VTT" | "TXT")
    ) {
        return Some(Backend::Subtitles);
    }
    if s == "TXT" && matches!(t, "HTML" | "RTF") {
        return Some(Backend::Text);
    }
    if crate::image_backend::supports(s, t) {
        return Some(Backend::Images);
    }
    if crate::media::supports(source, target) {
        return Some(Backend::Media);
    }
    if crate::archives::supports(s, t) {
        return Some(Backend::Archives);
    }
    if crate::sheets::supports(s, t) {
        return Some(Backend::Sheets);
    }
    if crate::documents::supports(s, t) {
        return Some(Backend::Documents);
    }
    None
}

pub(crate) fn extensions() -> BTreeMap<String, FormatId> {
    let mut extensions = BTreeMap::new();
    for spec in all() {
        let name = spec.source.name.to_ascii_lowercase();
        if name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.') {
            extensions.insert(name, spec.source.clone());
        }
    }
    for (alias, main) in [
        ("jpeg", "jpg"),
        ("tif", "tiff"),
        ("aif", "aiff"),
        ("pgm", "ppm"),
        ("pbm", "ppm"),
        ("mpg", "mpeg"),
        ("m2ts", "mts"),
        ("rmvb", "rm"),
        ("htm", "html"),
        ("yml", "yaml"),
        ("heif", "heic"),
        ("cr3", "cr2"),
        ("sqlite3", "sqlite"),
    ] {
        if let Some(format) = extensions.get(main).cloned() {
            extensions.insert(alias.into(), format);
        }
    }
    extensions
}

impl ConversionSpec {
    pub(crate) fn input_limit(&self) -> u64 {
        if self.backend == Some(Backend::Media) {
            8 * 1024 * 1024 * 1024
        } else {
            crate::convert::MAX_INPUT_BYTES
        }
    }
    pub(crate) fn output_limit(&self) -> u64 {
        if self.backend == Some(Backend::Media) {
            8 * 1024 * 1024 * 1024
        } else {
            crate::convert::MAX_OUTPUT_BYTES
        }
    }
    pub(crate) fn menu_label(&self) -> String {
        let target = self.target.name.as_str();
        let note = if self.source.category == "video" && matches!(target, "PNG" | "JPG") {
            "первый кадр"
        } else if self.source.category == "video" && target == "GIF" {
            "первые 10 секунд"
        } else if self.source.name == "GIF" && self.target.category == "image" {
            "первый кадр"
        } else if self.source.name == "TIFF" && self.target.category == "image" {
            "страница 1"
        } else if self.source.category == "sheet"
            && matches!(target, "CSV" | "TSV" | "JSON" | "XML")
        {
            "первый лист"
        } else if target == "ALAC" {
            "M4A"
        } else if target == "XML" && self.backend == Some(Backend::Data) {
            "mc-data"
        } else if self.source.category == "image" && target == "JPG" {
            "белый фон"
        } else {
            ""
        };
        if note.is_empty() {
            target.to_owned()
        } else {
            format!("{target} ({note})")
        }
    }
}

fn parse_table(markdown: &str) -> Vec<ConversionSpec> {
    let mut category = "image";
    let mut pairs = BTreeMap::new();
    for line in markdown.lines() {
        if line.starts_with("## 4.") {
            break;
        }
        if line.starts_with("### ") {
            category = if line.contains("Изображения") {
                "image"
            } else if line.contains("Аудио") {
                "audio"
            } else if line.contains("Видео") {
                "video"
            } else if line.contains("Документы") {
                "document"
            } else if line.contains("Электронные таблицы") {
                "sheet"
            } else if line.contains("Презентации") {
                "presentation"
            } else if line.contains("Электронные книги") {
                "ebook"
            } else if line.contains("Архивы") {
                "archive"
            } else if line.contains("Структурированные") {
                "data"
            } else if line.contains("Шрифты") {
                "font"
            } else if line.contains("3D-") {
                "model"
            } else if line.contains("Субтитры") {
                "subtitle"
            } else if line.contains("Образы") {
                "disk"
            } else {
                "geo"
            };
        }
        if !line.starts_with("| ") {
            continue;
        }
        let columns: Vec<_> = line.split('|').map(str::trim).collect();
        if columns.len() < 4 || columns[1] == "Исходный формат" {
            continue;
        }
        let source = canonical(columns[1], category);
        for raw_target in columns[2].split(',') {
            let target = canonical(raw_target, category);
            if source == target {
                continue;
            }
            let key = (source.key(), target.key());
            pairs.entry(key).or_insert_with(|| ConversionSpec {
                backend: implementation(&source, &target),
                source: source.clone(),
                target,
            });
        }
    }
    pairs.into_values().collect()
}

pub(crate) fn identify(path: &Path) -> Result<FormatId> {
    let name = path
        .file_name()
        .ok_or_else(|| Error::invalid("ожидается путь к файлу"))?
        .to_string_lossy()
        .to_ascii_uppercase();
    for compound in ["TAR.GZ", "TAR.BZ2", "TAR.XZ", "TAR.ZST"] {
        if name.ends_with(&format!(".{compound}")) {
            return Ok(canonical(compound, "archive"));
        }
    }
    let extension = path
        .extension()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::invalid("у файла нет известного расширения"))?;
    let upper = extension.to_ascii_uppercase();
    if upper == "RAW" {
        return Err(Error::invalid(
            ".raw неоднозначен: RAW камеры и RAW диска — разные форматы",
        ));
    }
    let format = canonical(&upper, "unknown");
    all()
        .iter()
        .find(|p| p.source.name == format.name)
        .map(|p| p.source.clone())
        .ok_or_else(|| Error::Unsupported(format!("расширение .{extension}")))
}

pub(crate) fn find(source: &FormatId, target: &str) -> Result<&'static ConversionSpec> {
    let target = canonical(&target.to_ascii_uppercase(), source.category);
    let spec = all()
        .iter()
        .find(|p| &p.source == source && p.target.name == target.name)
        .ok_or_else(|| Error::Unsupported(format!("{} → {}", source.name, target.name)))?;
    if !spec.available() {
        return Err(Error::Unavailable(format!(
            "{} → {}: {}",
            source.name,
            target.name,
            spec.reason()
        )));
    }
    Ok(spec)
}

pub(crate) fn targets(source: &FormatId) -> Vec<&'static ConversionSpec> {
    all()
        .iter()
        .filter(|p| &p.source == source && p.available())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_deduplicated_and_covers_the_catalog() {
        assert!(all().len() > 750);
        let keys: std::collections::BTreeSet<_> = all()
            .iter()
            .map(|p| (p.source.key(), p.target.key()))
            .collect();
        assert_eq!(keys.len(), all().len());
        assert!(
            all()
                .iter()
                .any(|p| p.source.key() == "disk/vhd" && p.target.key() == "disk/raw")
        );
        assert!(
            all()
                .iter()
                .any(|p| p.source.key() == "image/raw" && p.target.name == "DNG")
        );
        assert!(
            all()
                .iter()
                .any(|p| p.source.name == "MP4" && p.target.name == "WAV")
        );
    }
    #[test]
    fn aliases_and_compound_extensions_are_recognized() {
        assert_eq!(identify(Path::new("Фото.JPEG")).unwrap().name, "JPG");
        assert_eq!(identify(Path::new("a.tar.gz")).unwrap().name, "TAR.GZ");
        assert_eq!(identify(Path::new("a.cr3")).unwrap().name, "CR2");
        assert!(identify(Path::new("a.raw")).is_err());
    }
    #[test]
    fn planned_pairs_are_never_available() {
        let source = identify(Path::new("a.midi")).unwrap();
        assert!(targets(&source).is_empty());
        assert!(matches!(find(&source, "wav"), Err(Error::Unavailable(_))));
        assert!(find(&identify(Path::new("a.csv")).unwrap(), "jsonl").is_err());
    }
}
