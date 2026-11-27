//! Archive conversion validates every path and writes only fresh ordinary files.

use crate::{
    convert,
    error::{Error, Result},
};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Seek},
    path::{Path, PathBuf},
};

const ARCHIVES: &[&str] = &["ZIP", "7Z", "TAR", "TAR.GZ", "TAR.BZ2", "TAR.XZ", "TAR.ZST"];
const STREAMS: &[&str] = &["GZ", "BZ2", "XZ", "ZST"];
pub(crate) fn supports(source: &str, target: &str) -> bool {
    (ARCHIVES.contains(&source) && ARCHIVES.contains(&target))
        || (STREAMS.contains(&source) && STREAMS.contains(&target))
}
fn invalid(error: impl std::fmt::Display) -> Error {
    Error::invalid(format!("архив: {error}"))
}
fn open(path: &Path) -> Result<File> {
    File::open(path).map_err(|e| Error::io("не удалось открыть архив", path, e))
}
fn create(path: &Path) -> Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| Error::io("не удалось создать файл архива", path, e))
}

fn safe_relative(name: &str) -> Result<PathBuf> {
    let name = name.replace('\\', "/");
    if name.starts_with('/')
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, ':' | '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err(invalid("опасный путь или недопустимое Windows-имя"));
    }
    let mut result = PathBuf::new();
    for component in name.split('/') {
        if component.is_empty() || component == "." {
            continue;
        }
        if component == ".."
            || component.ends_with(['.', ' '])
            || component.encode_utf16().count() > 240
        {
            return Err(invalid(
                "путь выходит за пределы папки или имеет неоднозначное имя",
            ));
        }
        let device = component
            .split('.')
            .next()
            .unwrap_or(component)
            .to_ascii_uppercase();
        if matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$")
            || (device.len() == 4
                && (device.starts_with("COM") || device.starts_with("LPT"))
                && matches!(device.as_bytes()[3], b'1'..=b'9'))
        {
            return Err(invalid("имя системного устройства Windows"));
        }
        result.push(component);
    }
    if result.as_os_str().is_empty() {
        return Err(invalid("пустое имя записи"));
    }
    Ok(result)
}

struct Budget {
    remaining: u64,
    count: usize,
    names: BTreeSet<String>,
}
impl Budget {
    fn new() -> Self {
        Self {
            remaining: convert::MAX_OUTPUT_BYTES,
            count: 0,
            names: BTreeSet::new(),
        }
    }
    fn entry(&mut self, name: &str, size: u64) -> Result<PathBuf> {
        self.count += 1;
        if self.count > 10_000 {
            return Err(Error::Limit("архив: больше 10000 записей".into()));
        }
        if size > self.remaining {
            return Err(Error::Limit(
                "архив: больше 256 МиБ распакованных данных".into(),
            ));
        }
        let path = safe_relative(name)?;
        if !self.names.insert(path.to_string_lossy().to_lowercase()) {
            return Err(invalid("повторяющиеся имена записей"));
        }
        Ok(path)
    }
    fn copy(&mut self, reader: &mut dyn Read, path: &Path, declared: u64) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| Error::io("не удалось создать папку архива", parent, e))?;
        }
        let mut file = create(path)?;
        let copied = io::copy(&mut reader.take(self.remaining + 1), &mut file)
            .map_err(|e| Error::io("не удалось распаковать файл", path, e))?;
        if copied > self.remaining {
            return Err(Error::Limit(
                "архив: больше 256 МиБ распакованных данных".into(),
            ));
        }
        if copied != declared {
            return Err(invalid("фактический размер записи отличается от заголовка"));
        }
        self.remaining -= copied;
        Ok(())
    }
}

fn stream_reader(input: &Path, kind: &str) -> Result<Box<dyn Read>> {
    let file = BufReader::new(open(input)?);
    match kind {
        "GZ" => Ok(Box::new(flate2::read::MultiGzDecoder::new(file))),
        "BZ2" => Ok(Box::new(bzip2::read::MultiBzDecoder::new(file))),
        "XZ" => Ok(Box::new(lzma_rust2::XzReader::new(file, true))),
        "ZST" => Ok(Box::new(
            zstd::stream::read::Decoder::new(file).map_err(invalid)?,
        )),
        _ => Err(Error::Unsupported(kind.into())),
    }
}
fn decompress_stream(input: &Path, kind: &str, output: &Path) -> Result<()> {
    let mut reader = stream_reader(input, kind)?;
    let mut file = create(output)?;
    let size = io::copy(
        &mut reader.by_ref().take(convert::MAX_OUTPUT_BYTES + 1),
        &mut file,
    )
    .map_err(invalid)?;
    if size > convert::MAX_OUTPUT_BYTES {
        return Err(Error::Limit("распакованный поток больше 256 МиБ".into()));
    }
    Ok(())
}
fn compress_stream(input: &Path, kind: &str, output: &Path) -> Result<()> {
    let mut reader = BufReader::new(open(input)?);
    let file = create(output)?;
    let file = match kind {
        "GZ" => {
            let mut writer = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            io::copy(&mut reader, &mut writer).map_err(invalid)?;
            writer.finish().map_err(invalid)?
        }
        "BZ2" => {
            let mut writer = bzip2::write::BzEncoder::new(file, bzip2::Compression::default());
            io::copy(&mut reader, &mut writer).map_err(invalid)?;
            writer.finish().map_err(invalid)?
        }
        "XZ" => {
            let mut writer = lzma_rust2::XzWriter::new(file, lzma_rust2::XzOptions::with_preset(3))
                .map_err(invalid)?;
            io::copy(&mut reader, &mut writer).map_err(invalid)?;
            writer.finish().map_err(invalid)?
        }
        "ZST" => {
            let mut writer = zstd::stream::write::Encoder::new(file, 3).map_err(invalid)?;
            io::copy(&mut reader, &mut writer).map_err(invalid)?;
            writer.finish().map_err(invalid)?
        }
        _ => return Err(Error::Unsupported(kind.into())),
    };
    file.sync_all().map_err(invalid)
}

fn extract_zip(input: &Path, root: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(open(input)?).map_err(invalid)?;
    let mut budget = Budget::new();
    if archive.len() > 10_000 {
        return Err(Error::Limit("ZIP: больше 10000 записей".into()));
    }
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(invalid)?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0xf000 == 0xa000)
        {
            return Err(invalid("ссылки в ZIP не поддерживаются"));
        }
        let relative = budget.entry(entry.name(), entry.size())?;
        let path = root.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&path).map_err(invalid)?;
        } else {
            let size = entry.size();
            budget.copy(&mut entry, &path, size)?;
        }
    }
    Ok(())
}
fn extract_tar(input: &Path, root: &Path) -> Result<()> {
    let mut archive = tar::Archive::new(open(input)?);
    let mut budget = Budget::new();
    for entry in archive.entries().map_err(invalid)? {
        let mut entry = entry.map_err(invalid)?;
        let kind = entry.header().entry_type();
        if !kind.is_file() && !kind.is_dir() {
            return Err(invalid("TAR: ссылки и специальные записи запрещены"));
        }
        let name = entry
            .path()
            .map_err(invalid)?
            .to_str()
            .ok_or_else(|| invalid("TAR: имена должны быть UTF-8"))?
            .to_owned();
        if kind.is_dir() && matches!(name.as_str(), "." | "./") {
            continue;
        }
        let relative = budget.entry(&name, entry.size())?;
        let path = root.join(relative);
        if kind.is_dir() {
            fs::create_dir_all(&path).map_err(invalid)?;
        } else {
            let size = entry.size();
            budget.copy(&mut entry, &path, size)?;
        }
    }
    let mut file = archive.into_inner();
    let position = file.stream_position().map_err(invalid)?;
    let length = file.metadata().map_err(invalid)?.len();
    if position < length {
        let mut buffer = [0u8; 8192];
        loop {
            let count = file.read(&mut buffer).map_err(invalid)?;
            if count == 0 {
                break;
            }
            if buffer[..count].iter().any(|b| *b != 0) {
                return Err(invalid("данные после конца TAR не поддерживаются"));
            }
        }
    }
    Ok(())
}
fn extract_seven(input: &Path, root: &Path) -> Result<()> {
    let mut budget = Budget::new();
    let mut archive = sevenz_rust2::ArchiveReader::open(input, sevenz_rust2::Password::empty())
        .map_err(invalid)?;
    archive.set_thread_count(2);
    if archive.archive().files.len() > 10_000 {
        return Err(Error::Limit("7Z: больше 10000 записей".into()));
    }
    archive
        .for_each_entries(|entry, reader| {
            let result = (|| -> Result<()> {
                if entry.is_anti_item()
                    || entry.windows_attributes() & 0x400 != 0
                    || (entry.windows_attributes() >> 16) & 0xf000 == 0xa000
                {
                    return Err(invalid("ссылки и anti-items в 7Z запрещены"));
                }
                if entry.is_directory() && entry.name().is_empty() {
                    return Ok(());
                }
                let relative = budget.entry(entry.name(), entry.size())?;
                let path = root.join(relative);
                if entry.is_directory() {
                    fs::create_dir_all(&path).map_err(invalid)?;
                } else {
                    budget.copy(reader, &path, entry.size())?;
                }
                Ok(())
            })();
            result
                .map(|()| true)
                .map_err(|e| sevenz_rust2::Error::Other(e.to_string().into()))
        })
        .map_err(invalid)
}

fn files(root: &Path) -> Result<Vec<PathBuf>> {
    fn walk(root: &Path, result: &mut Vec<PathBuf>) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(root)
            .map_err(invalid)?
            .collect::<io::Result<_>>()
            .map_err(invalid)?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let kind = entry.file_type().map_err(invalid)?;
            if kind.is_symlink() {
                return Err(invalid("ссылки запрещены"));
            }
            let path = entry.path();
            result.push(path.clone());
            if result.len() > 10_000 {
                return Err(Error::Limit("больше 10000 записей".into()));
            }
            if kind.is_dir() {
                walk(&path, result)?;
            }
        }
        Ok(())
    }
    let mut result = Vec::new();
    walk(root, &mut result)?;
    Ok(result)
}
fn pack(root: &Path, kind: &str, output: &Path) -> Result<()> {
    let paths = files(root)?;
    match kind {
        "ZIP" => {
            let mut zip = zip::ZipWriter::new(create(output)?);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for path in paths {
                let relative = path
                    .strip_prefix(root)
                    .map_err(invalid)?
                    .to_str()
                    .ok_or_else(|| invalid("неверное имя"))?
                    .replace('\\', "/");
                if path.is_dir() {
                    zip.add_directory(format!("{relative}/"), options)
                        .map_err(invalid)?;
                } else {
                    zip.start_file(relative, options).map_err(invalid)?;
                    io::copy(&mut open(&path)?, &mut zip).map_err(invalid)?;
                }
            }
            zip.finish().map_err(invalid)?.sync_all().map_err(invalid)?;
        }
        "TAR" => {
            let mut builder = tar::Builder::new(create(output)?);
            for path in paths {
                let relative = path.strip_prefix(root).map_err(invalid)?;
                if path.is_dir() {
                    builder.append_dir(relative, &path).map_err(invalid)?;
                } else {
                    let mut file = open(&path)?;
                    let mut header = tar::Header::new_gnu();
                    header.set_mode(0o644);
                    header.set_size(file.metadata().map_err(invalid)?.len());
                    header.set_mtime(0);
                    header.set_cksum();
                    builder
                        .append_data(&mut header, relative, &mut file)
                        .map_err(invalid)?;
                }
            }
            builder
                .into_inner()
                .map_err(invalid)?
                .sync_all()
                .map_err(invalid)?;
        }
        "7Z" => {
            let mut writer = sevenz_rust2::ArchiveWriter::new(create(output)?).map_err(invalid)?;
            for path in paths {
                let name = path
                    .strip_prefix(root)
                    .map_err(invalid)?
                    .to_str()
                    .ok_or_else(|| invalid("неверное имя"))?
                    .replace('\\', "/");
                let entry = sevenz_rust2::ArchiveEntry::from_path(&path, name);
                if path.is_dir() {
                    writer
                        .push_archive_entry::<File>(entry, None)
                        .map_err(invalid)?;
                } else {
                    writer
                        .push_archive_entry(entry, Some(open(&path)?))
                        .map_err(invalid)?;
                }
            }
            writer
                .finish()
                .map_err(invalid)?
                .sync_all()
                .map_err(invalid)?;
        }
        _ => return Err(Error::Unsupported(kind.into())),
    }
    Ok(())
}

pub(crate) fn convert(input: &Path, source: &str, output: &Path, target: &str) -> Result<()> {
    let work = output
        .parent()
        .ok_or_else(|| invalid("нет рабочей папки"))?;
    if STREAMS.contains(&source) {
        let raw = work.join("decompressed.raw");
        decompress_stream(input, source, &raw)?;
        return compress_stream(&raw, target, output);
    }
    let root = work.join("archive-content");
    fs::create_dir(&root).map_err(invalid)?;
    match source {
        "ZIP" => extract_zip(input, &root)?,
        "7Z" => extract_seven(input, &root)?,
        "TAR" => extract_tar(input, &root)?,
        source if source.starts_with("TAR.") => {
            let tar = work.join("decoded.tar");
            decompress_stream(input, &source[4..], &tar)?;
            extract_tar(&tar, &root)?;
        }
        _ => return Err(Error::Unsupported(source.into())),
    }
    if let Some(compression) = target.strip_prefix("TAR.") {
        let tar = work.join("encoded.tar");
        pack(&root, "TAR", &tar)?;
        compress_stream(&tar, compression, output)
    } else {
        pack(&root, target, output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsafe_archive_paths_are_rejected_on_every_platform() {
        for name in [
            "../escape",
            "/absolute",
            "C:/file",
            "a/../../b",
            "a:stream",
            "CON.txt",
            "folder/NUL",
            "a. ",
            "a\nfile",
            "\\\\server\\file",
        ] {
            assert!(safe_relative(name).is_err(), "{name}");
        }
        assert_eq!(
            safe_relative("./папка/файл.txt").unwrap(),
            Path::new("папка").join("файл.txt")
        );
    }
    #[test]
    fn archive_budget_rejects_duplicate_case_and_bombs() {
        let mut budget = Budget::new();
        budget.entry("A.txt", 1).unwrap();
        assert!(budget.entry("a.txt", 1).is_err());
        assert!(budget.entry("big", convert::MAX_OUTPUT_BYTES + 1).is_err());
    }
    #[test]
    fn seven_zip_preserves_empty_files_and_directories_without_deletion_markers() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let fixture = Fixture(
            std::env::temp_dir().join(format!("mc-7z-test-{}-{nonce}", std::process::id())),
        );
        fs::create_dir(&fixture.0).unwrap();
        let content = fixture.0.join("content");
        fs::create_dir(&content).unwrap();
        fs::create_dir(content.join("empty-directory")).unwrap();
        fs::write(content.join("empty-file"), []).unwrap();
        let archive = fixture.0.join("result.7z");
        pack(&content, "7Z", &archive).unwrap();
        let reader =
            sevenz_rust2::ArchiveReader::open(&archive, sevenz_rust2::Password::empty()).unwrap();
        assert_eq!(reader.archive().files.len(), 2);
        assert!(
            reader
                .archive()
                .files
                .iter()
                .all(|entry| !entry.is_anti_item())
        );
        let extracted = fixture.0.join("extracted");
        fs::create_dir(&extracted).unwrap();
        extract_seven(&archive, &extracted).unwrap();
        assert!(extracted.join("empty-directory").is_dir());
        assert_eq!(fs::metadata(extracted.join("empty-file")).unwrap().len(), 0);
    }
}
