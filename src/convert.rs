//! Conversion jobs run in a bounded worker and publish a new file atomically.

use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use crate::{
    catalog::{self, Backend},
    error::{Error, Result},
};

pub(crate) const MAX_INPUT_BYTES: u64 = 128 * 1024 * 1024;
pub(crate) const MAX_TEXT_BYTES: u64 = 16 * 1024 * 1024;
pub(crate) const MAX_OUTPUT_BYTES: u64 = 256 * 1024 * 1024;
pub(crate) const MAX_PIXELS: u64 = 32_000_000;

#[derive(Clone, Debug)]
pub(crate) struct Options {
    /// One-based frame/page index; the UI always exposes this selection.
    pub(crate) frame: u32,
    pub(crate) quality: u8,
    pub(crate) background: [u8; 3],
}
impl Default for Options {
    fn default() -> Self {
        Self {
            frame: 1,
            quality: 90,
            background: [255; 3],
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Request {
    pub(crate) input: PathBuf,
    pub(crate) target: String,
    pub(crate) directory: Option<PathBuf>,
    pub(crate) options: Options,
    pub(crate) timeout: Duration,
}

#[derive(Debug)]
pub(crate) struct ConversionResult {
    pub(crate) output: PathBuf,
    pub(crate) warning: String,
}

pub(crate) fn validate_options(options: &Options) -> Result<()> {
    if options.frame == 0 {
        return Err(Error::invalid("номер страницы/кадра начинается с 1"));
    }
    if !(1..=100).contains(&options.quality) {
        return Err(Error::invalid("качество JPG: 1–100"));
    }
    Ok(())
}

pub(crate) fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let file = File::open(path).map_err(|e| Error::io("не удалось открыть файл", path, e))?;
    let metadata = file
        .metadata()
        .map_err(|e| Error::io("не удалось прочитать свойства", path, e))?;
    if !metadata.is_file() {
        return Err(Error::invalid("ожидается обычный файл"));
    }
    if metadata.len() > limit {
        return Err(Error::Limit(format!(
            "размер входа больше {} МиБ",
            limit / 1024 / 1024
        )));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| Error::io("не удалось прочитать файл", path, e))?;
    if bytes.len() as u64 > limit {
        return Err(Error::Limit("файл вырос во время чтения".into()));
    }
    if bytes.is_empty() {
        return Err(Error::invalid("пустой файл"));
    }
    Ok(bytes)
}

pub(crate) fn run(request: &Request, cancelled: &AtomicBool) -> Result<ConversionResult> {
    run_with_progress(request, cancelled, || Ok(()))
}

pub(crate) fn run_with_progress(
    request: &Request,
    cancelled: &AtomicBool,
    mut update: impl FnMut() -> Result<()>,
) -> Result<ConversionResult> {
    update()?;
    validate_options(&request.options)?;
    let input = fs::canonicalize(&request.input)
        .map_err(|e| Error::io("не удалось найти исходный файл", &request.input, e))?;
    let metadata =
        fs::metadata(&input).map_err(|e| Error::io("не удалось прочитать свойства", &input, e))?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(Error::invalid("ожидается непустой обычный файл"));
    }
    let source = catalog::identify(&input)?;
    let spec = catalog::find(&source, &request.target)?;
    if metadata.len() > spec.input_limit() {
        return Err(Error::Limit(format!(
            "размер входа больше {} МиБ",
            spec.input_limit() / 1024 / 1024
        )));
    }
    if cancelled.load(Ordering::Relaxed) {
        return Err(Error::Cancelled);
    }
    let parent = input
        .parent()
        .ok_or_else(|| Error::invalid("не найдена папка исходника"))?;
    let directory = fs::canonicalize(request.directory.as_deref().unwrap_or(parent))
        .map_err(|e| Error::io("не удалось открыть папку результата", parent, e))?;
    if !directory.is_dir() {
        return Err(Error::invalid("папка результата не существует"));
    }
    let work = WorkDirectory::new(&directory)?;
    // Office's profile loader still uses MAX_PATH internally. Keep its private files
    // in a short local temp path, owned by the parent so cancellation also removes them.
    let office_work = (spec.backend == Some(Backend::Documents))
        .then(|| WorkDirectory::new(&std::env::temp_dir()))
        .transpose()?;
    let backend_work = office_work.as_ref().map_or(&work.path, |work| &work.path);
    let backend_payload = backend_work.join(format!("result.{}", spec.target.extension()));
    let payload = work
        .path
        .join(format!("result.{}", spec.target.extension()));
    let log_path = work.path.join("worker.log");
    let gate = work.path.join("start.gate");
    let log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&log_path)
        .map_err(|e| Error::io("не удалось создать журнал", &log_path, e))?;
    let executable = std::env::current_exe()
        .map_err(|e| Error::io("не найден исполняемый файл", Path::new("."), e))?;
    let color = request.options.background;
    let mut command = Command::new(executable);
    command
        .arg("--worker")
        .arg(&input)
        .arg(&spec.target.name)
        .arg(&payload)
        .arg(request.options.frame.to_string())
        .arg(request.options.quality.to_string())
        .arg(format!("{:02X}{:02X}{:02X}", color[0], color[1], color[2]))
        .arg(&gate)
        .arg(backend_work)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let child = command
        .spawn()
        .map_err(|e| Error::io("не удалось запустить обработчик", &input, e))?;
    let mut child = ChildGuard(child);
    #[cfg(windows)]
    let _job = crate::windows::limit_worker(&child.0)?;
    // Start only after Job Object assignment, so all backend descendants inherit the resource limits.
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&gate)
        .map_err(|e| Error::io("не удалось запустить задачу", &gate, e))?;
    let start = Instant::now();
    loop {
        update()?;
        if cancelled.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        if start.elapsed() >= request.timeout {
            return Err(Error::Timeout);
        }
        if fs::metadata(&payload).is_ok_and(|m| m.len() > spec.output_limit())
            || fs::metadata(&backend_payload).is_ok_and(|m| m.len() > spec.output_limit())
            || fs::metadata(&log_path).is_ok_and(|m| m.len() > 65_536)
        {
            return Err(Error::Limit("размер результата/журнала".into()));
        }
        if let Some(status) = child
            .0
            .try_wait()
            .map_err(|e| Error::io("не удалось проверить обработчик", &input, e))?
        {
            if !status.success() {
                let message = fs::read_to_string(&log_path)
                    .unwrap_or_else(|_| "обработчик завершился без сообщения".to_owned());
                return Err(Error::invalid(format!("{} (код {status})", message.trim())));
            }
            break;
        }
        thread::sleep(Duration::from_millis(35));
    }
    update()?;
    if cancelled.load(Ordering::Relaxed) {
        return Err(Error::Cancelled);
    }
    let size = fs::metadata(&payload)
        .map_err(|e| Error::io("обработчик не создал результат", &payload, e))?
        .len();
    if size == 0 || size > spec.output_limit() {
        return Err(Error::Limit("пустой или слишком большой результат".into()));
    }
    let stem = input
        .file_stem()
        .ok_or_else(|| Error::invalid("неверное имя файла"))?;
    for suffix in 0..10_000 {
        update()?;
        if cancelled.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let mut filename = OsString::from(stem);
        filename.push(if suffix == 0 {
            ".converted".to_owned()
        } else {
            format!(".converted ({suffix})")
        });
        filename.push(format!(".{}", spec.target.extension()));
        let output = directory.join(filename);
        match publish_new(&payload, &output) {
            Ok(()) => {
                let mut warning = spec.warning().to_owned();
                if source.name == "LRC" {
                    warning.push_str(" Конец последней строки LRC: начало + 5 секунд.");
                }
                return Ok(ConversionResult { output, warning });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(Error::io("не удалось сохранить результат", &output, e)),
        }
    }
    Err(Error::Limit(
        "не удалось подобрать свободное имя результата".into(),
    ))
}

struct ChildGuard(std::process::Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        // Killing an already exited process is harmless; reap it before scratch cleanup.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct WorkDirectory {
    path: PathBuf,
}
impl WorkDirectory {
    fn new(parent: &Path) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for _ in 0..1000 {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".mediaconvertor-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(Error::io("не удалось создать временную папку", &path, e)),
            }
        }
        Err(Error::Limit("слишком много временных папок".into()))
    }
}
impl Drop for WorkDirectory {
    fn drop(&mut self) {
        // Closing a Windows job terminates descendants asynchronously. A dying tool can
        // briefly retain a file handle after the worker has already been reaped.
        for _ in 0..20 {
            match fs::remove_dir_all(&self.path) {
                Ok(()) => break,
                Err(error)
                    if cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32 | 145)) =>
                {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(_) => break,
            }
        }
    }
}

pub(crate) fn publish_new(source: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        crate::windows::move_new(source, target)
    }
    #[cfg(not(windows))]
    {
        fs::hard_link(source, target)?;
        fs::remove_file(source)
    }
}

pub(crate) fn worker(
    input: &Path,
    target: &str,
    output: &Path,
    options: &Options,
    backend_work: &Path,
) -> Result<()> {
    validate_options(options)?;
    // Workers write only a fresh file. They never overwrite an input or an existing result.
    if output
        .try_exists()
        .map_err(|e| Error::io("не удалось проверить путь результата", output, e))?
    {
        return Err(Error::invalid("результат уже существует"));
    }
    let source = catalog::identify(input)?;
    let spec = catalog::find(&source, target)?;
    match spec.backend {
        Some(Backend::Data | Backend::Subtitles | Backend::Text) => {
            let bytes = read_limited(input, MAX_TEXT_BYTES)?;
            let text = std::str::from_utf8(&bytes).map_err(|_| Error::invalid("поддерживается UTF-8 (с BOM или без); другие кодировки нужно преобразовать отдельно"))?;
            let result = match spec.backend {
                Some(Backend::Data) => crate::data::convert(text, &source.name, &spec.target.name)?,
                Some(Backend::Subtitles) => {
                    crate::subtitles::convert(text, &source.name, &spec.target.name)?
                }
                Some(Backend::Text) => crate::text::convert(text, &spec.target.name)?,
                _ => return Err(Error::invalid("неверный backend")),
            };
            if result.len() as u64 > MAX_OUTPUT_BYTES {
                return Err(Error::Limit("размер результата".into()));
            }
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(output)
                .map_err(|e| Error::io("не удалось создать результат", output, e))?;
            file.write_all(result.as_bytes())
                .and_then(|()| file.sync_all())
                .map_err(|e| Error::io("не удалось записать результат", output, e))?;
        }
        Some(Backend::Imaging) => {
            #[cfg(windows)]
            crate::windows::convert_image(input, &source.name, output, &spec.target.name, options)?;
            #[cfg(not(windows))]
            return Err(Error::Unavailable("нужен Windows Imaging Component".into()));
        }
        Some(Backend::Pcm) => {
            let bytes = read_limited(input, MAX_INPUT_BYTES)?;
            let result = crate::pcm::convert(&bytes, &source.name)?;
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(output)
                .map_err(|e| Error::io("не удалось создать аудио", output, e))?;
            file.write_all(&result)
                .and_then(|()| file.sync_all())
                .map_err(|e| Error::io("не удалось записать аудио", output, e))?;
        }
        Some(Backend::Images) => {
            crate::image_backend::convert(input, &source.name, output, &spec.target.name, options)?
        }
        Some(Backend::Media) => {
            crate::media::convert(input, &source, output, &spec.target, options)?
        }
        Some(Backend::Archives) => {
            crate::archives::convert(input, &source.name, output, &spec.target.name)?
        }
        Some(Backend::Sheets) => {
            crate::sheets::convert(input, &source.name, output, &spec.target.name)?
        }
        Some(Backend::Documents) => {
            let local_input = backend_work.join(format!("input.{}", source.extension()));
            let local_output = backend_work.join(format!("result.{}", spec.target.extension()));
            fs::copy(input, &local_input)
                .map_err(|e| Error::io("не удалось подготовить документ", input, e))?;
            crate::documents::convert(
                &local_input,
                &source.name,
                &local_output,
                &spec.target.name,
            )?;
            let mut destination = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .map_err(|e| Error::io("не удалось создать результат", output, e))?;
            let result = File::open(&local_output)
                .map_err(|e| Error::io("не найден результат документа", &local_output, e))?;
            let size = std::io::copy(&mut result.take(MAX_OUTPUT_BYTES + 1), &mut destination)
                .map_err(|e| Error::io("не удалось записать результат", output, e))?;
            if size > MAX_OUTPUT_BYTES {
                return Err(Error::Limit("результат документа больше 256 МиБ".into()));
            }
            destination
                .sync_all()
                .map_err(|e| Error::io("не удалось сохранить документ", output, e))?;
        }
        None => return Err(Error::Unavailable(spec.reason().into())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publication_never_replaces_existing_file() {
        let root = std::env::temp_dir();
        let work = WorkDirectory::new(&root).unwrap();
        let source = work.path.join("new");
        let target = work.path.join("existing");
        fs::write(&source, "new").unwrap();
        fs::write(&target, "original").unwrap();
        assert_eq!(
            publish_new(&source, &target).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&target).unwrap(), "original");
        fs::remove_file(&target).unwrap();
        publish_new(&source, &target).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "new");
    }
    #[test]
    fn worker_rejects_bad_input_without_a_partial_result() {
        let work = WorkDirectory::new(&std::env::temp_dir()).unwrap();
        let input = work.path.join("испорчен.json");
        let output = work.path.join("result.csv");
        fs::write(&input, b"not json").unwrap();
        assert!(worker(&input, "csv", &output, &Options::default(), &work.path).is_err());
        assert!(!output.exists());
        assert_eq!(fs::read(&input).unwrap(), b"not json");
    }
    #[test]
    fn cancellation_and_timeout_reap_workers_and_remove_scratch_files() {
        let work = WorkDirectory::new(&std::env::temp_dir()).unwrap();
        let input = work.path.join("отмена.csv");
        fs::write(&input, "name\nvalue\n").unwrap();
        let request = Request {
            input: input.clone(),
            target: "json".into(),
            directory: None,
            options: Options::default(),
            timeout: Duration::ZERO,
        };
        assert!(matches!(
            run(&request, &AtomicBool::new(true)),
            Err(Error::Cancelled)
        ));
        assert!(matches!(
            run(&request, &AtomicBool::new(false)),
            Err(Error::Timeout)
        ));
        assert_eq!(fs::read_dir(&work.path).unwrap().count(), 1);
        assert_eq!(fs::read_to_string(&input).unwrap(), "name\nvalue\n");
    }

    #[test]
    fn progress_cancellation_reaps_the_worker_and_preserves_the_source() {
        let work = WorkDirectory::new(&std::env::temp_dir()).unwrap();
        let input = work.path.join("отмена прогресса.csv");
        fs::write(&input, "name\nvalue\n").unwrap();
        let request = Request {
            input: input.clone(),
            target: "json".into(),
            directory: None,
            options: Options::default(),
            timeout: Duration::from_secs(10),
        };
        let cancelled = AtomicBool::new(false);
        let mut updates = 0;
        let result = run_with_progress(&request, &cancelled, || {
            updates += 1;
            if updates == 2 {
                cancelled.store(true, Ordering::Relaxed);
            }
            Ok(())
        });
        assert!(matches!(result, Err(Error::Cancelled)));
        assert_eq!(updates, 2);
        assert_eq!(fs::read_dir(&work.path).unwrap().count(), 1);
        assert_eq!(fs::read_to_string(&input).unwrap(), "name\nvalue\n");
    }

    #[cfg(windows)]
    #[test]
    fn scratch_cleanup_waits_for_a_terminating_tools_file_handle() {
        use std::os::windows::fs::OpenOptionsExt;
        let work = WorkDirectory::new(&std::env::temp_dir()).unwrap();
        let directory = work.path.clone();
        let locked = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(work.path.join("closing-tool.bin"))
            .unwrap();
        let tool = thread::spawn(move || {
            thread::sleep(Duration::from_millis(80));
            drop(locked);
        });
        drop(work);
        tool.join().unwrap();
        assert!(!directory.exists());
    }
}
