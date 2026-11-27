//! Accessible native controls; reentrant window messages never alias mutable application state.

use super::{
    ffi::*,
    shell,
    system::{last_error, wide, wide_str},
};
use crate::{
    catalog::{self, ConversionSpec},
    cli,
    convert::{self, ConversionResult, Options, Request},
    error::{Error, Result},
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

const CONVERT: u16 = 1;
const CANCEL: u16 = 2;
const PICK: u16 = 100;
const RESET: u16 = 101;
const INSTALL: u16 = 102;
const REMOVE: u16 = 103;
const TARGET: u16 = 104;
const DIRECTORY: u16 = 105;
const FRAME: u16 = 106;
const QUALITY: u16 = 107;
const BACKGROUND: u16 = 108;
const OPEN: u16 = 109;
const FILE: u16 = 110;
const SOURCE: u16 = 111;
const BACKEND: u16 = 112;
const WARNING: u16 = 113;
const LOG: u16 = 114;
const TITLE: u16 = 115;
const PROGRESS: u16 = 116;
const CHILD: u32 = 0x4000_0000 | 0x1000_0000;
const TAB: u32 = 0x0001_0000;

pub(crate) fn show_error(message: &str) {
    let text = wide_str(message);
    let title = wide_str("MediaConvertor");
    // SAFETY: both strings remain NUL-terminated for the modal call; null owner is permitted.
    unsafe {
        MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
    }
}

pub(crate) fn desktop(args: &[OsString]) -> Result<()> {
    let input = match args {
        [] => None,
        [flag, path] if flag == "--open" => Some(PathBuf::from(path)),
        [path]
            if !path.to_string_lossy().starts_with('-')
                && !matches!(
                    path.to_str(),
                    Some("install-menu" | "uninstall-menu" | "catalog" | "help")
                ) =>
        {
            Some(PathBuf::from(path))
        }
        _ => return cli::run(args.to_vec()),
    };
    window(input)
}

struct Font(Handle);
impl Font {
    fn new(size: i32, weight: i32, dpi: i32) -> Result<Self> {
        let face = wide_str("Segoe UI");
        // SAFETY: CreateFontW copies the live face name; parameters describe a normal scalable font.
        let font = unsafe {
            CreateFontW(
                -size * dpi / 96,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            )
        };
        if font.is_null() {
            Err(last_error("CreateFontW"))
        } else {
            Ok(Self(font))
        }
    }
}
impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: the app owns this font; controls have been destroyed or assigned replacement fonts.
        unsafe {
            DeleteObject(self.0);
        }
    }
}

struct App {
    hwnd: Hwnd,
    controls: BTreeMap<u16, Hwnd>,
    normal: Font,
    title: Font,
    dpi: i32,
    scroll: i32,
    input: Option<PathBuf>,
    specs: Vec<&'static ConversionSpec>,
    output: Option<PathBuf>,
    cancelled: Arc<AtomicBool>,
    receiver: Option<mpsc::Receiver<Result<ConversionResult>>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl App {
    fn new(hwnd: Hwnd, dpi: i32) -> Result<Self> {
        let mut app = Self {
            hwnd,
            controls: BTreeMap::new(),
            normal: Font::new(15, 400, dpi)?,
            title: Font::new(28, 600, dpi)?,
            dpi,
            scroll: 0,
            input: None,
            specs: Vec::new(),
            output: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            receiver: None,
            worker: None,
        };
        for (id, class, text, style, extended) in [
            (TITLE, "STATIC", "MediaConvertor", 0, 0),
            (
                200,
                "STATIC",
                "Конвертация файлов  ·  Windows 10 / 11  ·  Офлайн",
                0,
                0,
            ),
            (
                201,
                "STATIC",
                "1. Исходный файл — можно перетащить в это окно",
                0,
                0,
            ),
            (FILE, "EDIT", "Файл не выбран", TAB | 0x80 | 0x800, 0x200),
            (PICK, "BUTTON", "Выбрать файл…", TAB, 0),
            (
                SOURCE,
                "STATIC",
                "Выберите файл, чтобы увидеть доступные форматы.",
                0,
                0,
            ),
            (202, "STATIC", "2. Формат результата", 0, 0),
            (TARGET, "COMBOBOX", "", TAB | 3 | 0x0020_0000, 0),
            (BACKEND, "STATIC", "", 0, 0),
            (
                203,
                "STATIC",
                "Папка результата (пусто — рядом с исходным файлом)",
                0,
                0,
            ),
            (DIRECTORY, "EDIT", "", TAB | 0x80, 0x200),
            (RESET, "BUTTON", "Рядом с файлом", TAB, 0),
            (204, "STATIC", "Кадр / страница", 0, 0),
            (205, "STATIC", "Качество JPG, %", 0, 0),
            (206, "STATIC", "Фон, RRGGBB", 0, 0),
            (FRAME, "EDIT", "1", TAB | 0x80 | 0x2000, 0x200),
            (QUALITY, "EDIT", "90", TAB | 0x80 | 0x2000, 0x200),
            (BACKGROUND, "EDIT", "FFFFFF", TAB | 0x80, 0x200),
            (
                WARNING,
                "STATIC",
                "Конвертируются только реализованные направления. Список отложенных конвертаций — в DOWNLOADS.md.",
                0,
                0,
            ),
            (CONVERT, "BUTTON", "Конвертировать", TAB | 1, 0),
            (CANCEL, "BUTTON", "Отменить", TAB, 0),
            (OPEN, "BUTTON", "Открыть папку", TAB, 0),
            (PROGRESS, "msctls_progress32", "", 8, 0),
            (
                LOG,
                "EDIT",
                "Готов к работе. Оригиналы и существующие результаты сохраняются.",
                TAB | 0x4 | 0x40 | 0x800 | 0x0020_0000,
                0x200,
            ),
            (INSTALL, "BUTTON", "Добавить в ПКМ", TAB, 0),
            (REMOVE, "BUTTON", "Убрать из ПКМ", TAB, 0),
            (
                207,
                "STATIC",
                "Windows 11: пункт в «Показать дополнительные параметры».",
                0,
                0,
            ),
        ] {
            app.add(id, class, text, style, extended)?;
        }
        app.enable(CONVERT, false);
        app.enable(CANCEL, false);
        app.enable(OPEN, false);
        app.options_enabled(false);
        // SAFETY: app owns the top-level window; drop handling is implemented below.
        unsafe {
            DragAcceptFiles(hwnd, 1);
            SendMessageW(hwnd, 0x0401, usize::from(CONVERT), 0);
        }
        app.layout();
        Ok(app)
    }
    fn control(&self, id: u16) -> Hwnd {
        self.controls.get(&id).copied().unwrap_or(ptr::null_mut())
    }
    fn add(&mut self, id: u16, class: &str, text: &str, style: u32, extended: u32) -> Result<()> {
        let class = wide_str(class);
        let text = wide_str(text);
        // SAFETY: strings are live, parent is our window, and control IDs fit the HMENU convention for child windows.
        let control = unsafe {
            CreateWindowExW(
                extended,
                class.as_ptr(),
                text.as_ptr(),
                CHILD | style,
                0,
                0,
                0,
                0,
                self.hwnd,
                id as usize as Handle,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if control.is_null() {
            return Err(last_error("CreateWindowExW (control)"));
        }
        let font = if id == TITLE {
            self.title.0
        } else {
            self.normal.0
        };
        // SAFETY: WM_SETFONT stores a live font handle, kept by App for the lifetime of the controls.
        unsafe {
            SendMessageW(control, 0x30, font as usize, 1);
        }
        self.controls.insert(id, control);
        Ok(())
    }
    fn text(&self, id: u16, value: &str) {
        self.os_text(id, &OsString::from(value));
    }
    fn os_text(&self, id: u16, value: &std::ffi::OsStr) {
        let text = wide(value);
        // SAFETY: the child belongs to App; SetWindowTextW copies the live NUL-terminated string.
        unsafe {
            SetWindowTextW(self.control(id), text.as_ptr());
        }
    }
    fn value(&self, id: u16) -> OsString {
        let hwnd = self.control(id);
        // SAFETY: querying text of our own control needs no additional buffer.
        let len = unsafe { GetWindowTextLengthW(hwnd) }.clamp(0, 32767);
        let mut value = vec![0u16; len as usize + 1];
        // SAFETY: the vector has len+1 writable u16 slots; returned count excludes NUL.
        let count =
            unsafe { GetWindowTextW(hwnd, value.as_mut_ptr(), value.len() as i32) }.max(0) as usize;
        OsString::from_wide(&value[..count])
    }
    fn enable(&self, id: u16, enabled: bool) {
        // SAFETY: control is owned by this window and is accessed on the UI thread.
        unsafe {
            EnableWindow(self.control(id), i32::from(enabled));
        }
    }
    fn options_enabled(&self, enabled: bool) {
        for id in [FRAME, QUALITY, BACKGROUND] {
            self.enable(id, enabled);
        }
    }
    fn layout(&mut self) {
        let mut rect = Rect::default();
        // SAFETY: rect is valid writable RECT storage; hwnd is live.
        unsafe {
            GetClientRect(self.hwnd, &mut rect);
        }
        let scale = |n: i32| n * self.dpi / 96;
        let content = scale(735);
        let height = rect.bottom;
        self.scroll = self.scroll.clamp(0, (content - height).max(0));
        let info = ScrollInfo {
            size: size_of::<ScrollInfo>() as u32,
            mask: 7,
            min: 0,
            max: content - 1,
            page: height.max(1) as u32,
            position: self.scroll,
            track: 0,
        };
        // SAFETY: info is an initialized SCROLLINFO; this updates only the window's vertical scrollbar.
        unsafe {
            SetScrollInfo(self.hwnd, 1, &info, 1);
            GetClientRect(self.hwnd, &mut rect);
        }
        let width = rect.right;
        let margin = scale(24);
        let available = width - 2 * margin;
        let button = scale(155);
        let gap = scale(12);
        let move_control = |id: u16, x: i32, y: i32, w: i32, h: i32| {
            // SAFETY: child handles belong to the window; dimensions are clamped positive.
            unsafe {
                MoveWindow(
                    self.control(id),
                    x,
                    scale(y) - self.scroll,
                    w.max(1),
                    scale(h),
                    1,
                );
            }
        };
        move_control(TITLE, margin, 18, available, 38);
        move_control(200, margin, 60, available, 22);
        move_control(201, margin, 99, available, 22);
        move_control(FILE, margin, 126, available - button - gap, 32);
        move_control(PICK, width - margin - button, 126, button, 32);
        move_control(SOURCE, margin, 170, available, 38);
        move_control(202, margin, 214, available, 22);
        move_control(TARGET, margin, 241, scale(220), 230);
        move_control(
            BACKEND,
            margin + scale(238),
            246,
            (available - scale(238)).max(1),
            38,
        );
        move_control(203, margin, 291, available, 22);
        move_control(DIRECTORY, margin, 318, available - button - gap, 32);
        move_control(RESET, width - margin - button, 318, button, 32);
        for (label, edit, x, w) in [
            (204, FRAME, 0, 150),
            (205, QUALITY, 178, 150),
            (206, BACKGROUND, 356, 150),
        ] {
            move_control(label, margin + scale(x), 373, scale(w), 22);
            move_control(edit, margin + scale(x), 400, scale(w), 30);
        }
        move_control(WARNING, margin, 451, available, 79);
        move_control(CONVERT, margin, 546, scale(190), 38);
        move_control(CANCEL, margin + scale(202), 546, scale(125), 38);
        move_control(OPEN, width - margin - button, 546, button, 38);
        move_control(PROGRESS, margin, 599, available, 5);
        move_control(LOG, margin, 618, available, 55);
        move_control(INSTALL, margin, 690, button, 30);
        move_control(REMOVE, margin + button + gap, 690, button, 30);
        move_control(
            207,
            margin + 2 * (button + gap),
            689,
            (available - 2 * (button + gap)).max(1),
            42,
        );
    }
    fn select(&mut self, path: PathBuf) {
        if self.receiver.is_some() {
            return;
        }
        self.input = Some(path.clone());
        self.output = None;
        self.os_text(FILE, path.as_os_str());
        // SAFETY: these text queries/messages use our live edit control; the caret is placed at its checked text length.
        unsafe {
            let length = GetWindowTextLengthW(self.control(FILE)).max(0);
            SendMessageW(self.control(FILE), 0xb1, length as usize, length as isize);
            SendMessageW(self.control(FILE), 0xb7, 0, 0);
        }
        self.enable(OPEN, false);
        // SAFETY: CB_RESETCONTENT takes no pointers; the combo is our own dropdown list.
        unsafe {
            SendMessageW(self.control(TARGET), 0x14b, 0, 0);
        }
        self.specs.clear();
        match catalog::identify(&path) {
            Ok(source) => {
                self.specs = catalog::targets(&source);
                self.text(
                    SOURCE,
                    &format!(
                        "{}  ·  Доступных направлений: {}",
                        source.name,
                        self.specs.len()
                    ),
                );
                for spec in &self.specs {
                    let text = wide_str(&spec.target.name);
                    // SAFETY: CB_ADDSTRING synchronously copies the live string.
                    unsafe {
                        SendMessageW(self.control(TARGET), 0x143, 0, text.as_ptr() as isize);
                    }
                }
                if self.specs.is_empty() {
                    self.text(LOG,"Для этого формата нужен внешний движок. Скачивание и интеграция отложены; см. DOWNLOADS.md и CONVERSION_STATUS.md.");
                } else {
                    self.text(LOG,"Выберите формат и нажмите «Конвертировать». Файл будет сохранён под новым именем.");
                }
                // SAFETY: zero selects the first item, or harmlessly reports CB_ERR for an empty combo.
                unsafe {
                    SendMessageW(self.control(TARGET), 0x14e, 0, 0);
                }
            }
            Err(error) => {
                self.text(SOURCE, "Формат не распознан");
                self.text(LOG, &error.to_string());
            }
        }
        self.update_target();
    }
    fn selected(&self) -> Option<&'static ConversionSpec> {
        // SAFETY: CB_GETCURSEL returns an index or -1 and takes no pointers.
        let index = unsafe { SendMessageW(self.control(TARGET), 0x147, 0, 0) };
        usize::try_from(index)
            .ok()
            .and_then(|index| self.specs.get(index).copied())
    }
    fn update_target(&self) {
        let spec = self.selected();
        self.enable(CONVERT, spec.is_some() && self.receiver.is_none());
        self.enable(TARGET, !self.specs.is_empty() && self.receiver.is_none());
        self.text(
            BACKEND,
            spec.map_or(
                "Нет доступного направления",
                |spec| match spec.source.category {
                    "image" => "Изображение · одна страница / кадр",
                    "audio" => "PCM · с сохранением сэмплов",
                    "data" => "Данные · преобразование структуры",
                    "subtitle" => "Субтитры · текст и время",
                    _ => "Документ · экспорт текста",
                },
            ),
        );
        self.text(WARNING,spec.map_or("Необходимые внешние компоненты и причины отсрочки перечислены в DOWNLOADS.md. Приложение ничего не скачивает.",|s|s.warning()));
        let image = spec.is_some_and(|s| s.source.category == "image") && self.receiver.is_none();
        self.enable(FRAME, image);
        self.enable(
            QUALITY,
            image && spec.is_some_and(|s| s.target.name == "JPG"),
        );
        self.enable(
            BACKGROUND,
            image && spec.is_some_and(|s| matches!(s.target.name.as_str(), "JPG" | "BMP" | "GIF")),
        );
    }
    fn pick(&mut self) -> Result<()> {
        let mut filename = vec![0u16; 32768];
        let filter = wide_str("Все файлы\0*.*\0");
        let title = wide_str("Выберите исходный файл");
        let mut dialog = OpenFilename {
            size: size_of::<OpenFilename>() as u32,
            owner: self.hwnd,
            instance: ptr::null_mut(),
            filter: filter.as_ptr(),
            custom_filter: ptr::null_mut(),
            max_custom_filter: 0,
            filter_index: 1,
            file: filename.as_mut_ptr(),
            max_file: filename.len() as u32,
            file_title: ptr::null_mut(),
            max_file_title: 0,
            initial_dir: ptr::null(),
            title: title.as_ptr(),
            flags: 0x1000 | 0x800 | 0x80000 | 8,
            file_offset: 0,
            file_extension: 0,
            default_extension: ptr::null(),
            custom_data: 0,
            hook: 0,
            template: ptr::null(),
            reserved: ptr::null_mut(),
            reserved_word: 0,
            flags_ex: 0,
        };
        // SAFETY: dialog has SDK layout and all backing strings/buffers live throughout the modal call.
        if unsafe { GetOpenFileNameW(&mut dialog) } != 0 {
            let len = filename
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(filename.len());
            self.select(PathBuf::from(OsString::from_wide(&filename[..len])));
        } else {
            // SAFETY: reads the common-dialog error code after the failed/cancelled dialog.
            let error = unsafe { CommDlgExtendedError() };
            if error != 0 {
                return Err(Error::System {
                    operation: "GetOpenFileNameW",
                    code: error as i32,
                });
            }
        }
        Ok(())
    }
    fn start(&mut self) -> Result<()> {
        if self.receiver.is_some() {
            return Ok(());
        }
        let spec = self
            .selected()
            .ok_or_else(|| Error::invalid("выберите доступный формат"))?;
        let input = self
            .input
            .clone()
            .ok_or_else(|| Error::invalid("выберите исходный файл"))?;
        let parse = |id| {
            self.value(id)
                .to_string_lossy()
                .parse::<u32>()
                .map_err(|_| Error::invalid("неверный номер кадра или качество JPG"))
        };
        let mut options = Options::default();
        if spec.source.category == "image" {
            options.frame = parse(FRAME)?;
            if spec.target.name == "JPG" {
                options.quality = u8::try_from(parse(QUALITY)?)
                    .map_err(|_| Error::invalid("качество JPG: 1–100"))?;
            }
            if matches!(spec.target.name.as_str(), "JPG" | "BMP" | "GIF") {
                options.background = cli::background(&self.value(BACKGROUND).to_string_lossy())?;
            }
        }
        convert::validate_options(&options)?;
        let directory = self.value(DIRECTORY);
        let timeout = if spec.backend == Some(catalog::Backend::Media) {
            1800
        } else if spec.backend == Some(catalog::Backend::Documents) {
            300
        } else {
            120
        };
        let request = Request {
            input,
            target: spec.target.name.clone(),
            directory: if directory.is_empty() {
                None
            } else {
                Some(PathBuf::from(directory))
            },
            options,
            timeout: Duration::from_secs(timeout),
        };
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancelled);
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("conversion".into())
            .spawn(move || {
                let result = convert::run(&request, &worker_cancel);
                // Receiver is intentionally absent when the user closes the window.
                let _ = sender.send(result);
            })
            .map_err(|e| Error::io("не удалось запустить задачу", Path::new("."), e))?;
        self.cancelled = cancelled;
        self.receiver = Some(receiver);
        self.worker = Some(worker);
        self.output = None;
        for id in [
            CONVERT, PICK, TARGET, DIRECTORY, RESET, INSTALL, REMOVE, OPEN,
        ] {
            self.enable(id, false);
        }
        self.options_enabled(false);
        self.enable(CANCEL, true);
        self.text(
            LOG,
            &format!("Выполняется конвертация… Тайм-аут: {timeout} секунд. Можно отменить или закрыть окно."),
        );
        // SAFETY: the progress control is live; PBM_SETMARQUEE takes a Boolean and interval, not pointers.
        unsafe {
            SendMessageW(self.control(PROGRESS), 0x40a, 1, 25);
        }
        Ok(())
    }
    fn poll(&mut self) {
        let result = match self.receiver.as_ref().map(|r| r.try_recv()) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Err(Error::invalid("задача завершилась без результата"))
            }
            _ => return,
        };
        self.receiver = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        for id in [PICK, DIRECTORY, RESET, INSTALL, REMOVE] {
            self.enable(id, true);
        }
        self.enable(CANCEL, false);
        // SAFETY: stop the progress marquee on our own control.
        unsafe {
            SendMessageW(self.control(PROGRESS), 0x40a, 0, 0);
        }
        match result {
            Ok(result) => {
                self.text(LOG, &format!("Готово: {}", result.output.display()));
                self.output = Some(result.output);
                self.enable(OPEN, true);
            }
            Err(error) => self.text(LOG, &error.to_string()),
        }
        self.update_target();
    }
    fn command(&mut self, id: u16, notification: u16) -> Result<()> {
        match id {
            PICK => self.pick()?,
            RESET => self.text(DIRECTORY, ""),
            TARGET if notification == 1 => self.update_target(),
            CONVERT => self.start()?,
            CANCEL if self.receiver.is_some() => {
                self.cancelled.store(true, Ordering::Relaxed);
                self.enable(CANCEL, false);
                self.text(LOG, "Отмена…");
            }
            INSTALL => {
                let path = std::env::current_exe()
                    .map_err(|e| Error::io("не найдено приложение", Path::new("."), e))?;
                shell::install_menu(&path)?;
                self.text(LOG,"Пункт ПКМ добавлен для текущего пользователя. Windows 11: «Показать дополнительные параметры». Сохраните EXE по этому пути.");
            }
            REMOVE => {
                shell::uninstall_menu()?;
                self.text(LOG, "Пункт MediaConvertor удалён из контекстного меню.");
            }
            OPEN => {
                if let Some(folder) = self.output.as_deref().and_then(Path::parent) {
                    open_folder(self.hwnd, folder)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn dropped(&mut self, drop: FileDrop) -> Result<()> {
        self.select(drop.path()?);
        Ok(())
    }
}

struct FileDrop(Handle);
impl FileDrop {
    /// # Safety
    /// The handle must be a valid HDROP, with ownership transferred to this wrapper.
    unsafe fn from_raw(handle: Handle) -> Self {
        Self(handle)
    }
    fn path(&self) -> Result<PathBuf> {
        let drop = self.0;
        // SAFETY: WM_DROPFILES transfers ownership of the HDROP; first query asks for its item count.
        let count = unsafe { DragQueryFileW(drop, u32::MAX, ptr::null_mut(), 0) };
        if count == 1 {
            // SAFETY: querying one filename length needs no buffer.
            let len = unsafe { DragQueryFileW(drop, 0, ptr::null_mut(), 0) };
            if len == 0 || len > 32767 {
                return Err(Error::invalid("неверная длина пути перетащенного файла"));
            }
            let mut path = vec![0u16; len as usize + 1];
            // SAFETY: the allocated buffer fits the filename and trailing NUL.
            let copied = unsafe { DragQueryFileW(drop, 0, path.as_mut_ptr(), path.len() as u32) };
            if copied != len {
                return Err(Error::invalid(
                    "не удалось прочитать путь перетащенного файла",
                ));
            }
            Ok(PathBuf::from(OsString::from_wide(&path[..len as usize])))
        } else {
            Err(Error::invalid(
                "перетащите один файл; пакетная обработка не включена",
            ))
        }
    }
}
impl Drop for FileDrop {
    fn drop(&mut self) {
        // SAFETY: releases the HDROP exactly once, after all filename copies are complete.
        unsafe {
            DragFinish(self.0);
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn open_folder(hwnd: Hwnd, path: &Path) -> Result<()> {
    let operation = wide_str("open");
    let path = wide(path.as_os_str());
    // SAFETY: shell operation and directory are NUL-terminated; no executable arguments are interpolated.
    let result = unsafe {
        ShellExecuteW(
            hwnd,
            operation.as_ptr(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    } as isize;
    if result <= 32 {
        return Err(Error::System {
            operation: "открытие папки",
            code: result as i32,
        });
    }
    Ok(())
}

struct WindowState {
    app: RefCell<Option<App>>,
}

/// # Safety
/// Called by Windows only for our registered class, with message-specific pointer validity.
unsafe extern "system" fn window_proc(
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    // No Rust panic may cross the Windows callback ABI.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        dispatch(hwnd, message, wparam, lparam)
    })) {
        Ok(result) => result,
        Err(_) => {
            // SAFETY: posting thread-local quit requires no pointers.
            unsafe {
                PostQuitMessage(1);
            }
            0
        }
    }
}

fn dispatch(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize {
    if message == 0x81 {
        // SAFETY: WM_NCCREATE supplies a valid CREATESTRUCTW whose params was set by window().
        let state = unsafe { (*(lparam as *const CreateStruct)).params };
        // SAFETY: WindowState is boxed for the entire message loop; userdata stores only its address.
        unsafe {
            SetWindowLongPtrW(hwnd, -21, state as isize);
        }
        return 1;
    }
    if message == 2 {
        // SAFETY: WM_DESTROY terminates this UI thread's message loop.
        unsafe {
            PostQuitMessage(0);
        }
        return 0;
    }
    if message == 0x138 {
        // SAFETY: WM_CTLCOLORSTATIC passes a live device context; the system owns the returned brush.
        unsafe {
            SetBkMode(wparam as Handle, 1);
            return GetSysColorBrush(5) as isize;
        }
    }
    // SAFETY: userdata was set at WM_NCCREATE and remains valid until after the message loop.
    let state = unsafe { GetWindowLongPtrW(hwnd, -21) } as *const WindowState;
    if !state.is_null() {
        // SAFETY: state is owned by window() and is never freed from a callback.
        let state = unsafe { &*state };
        // Take and restore the app so reentrant SendMessage/modal dialogs cannot alias &mut App.
        let app = state.app.borrow_mut().take();
        if let Some(mut app) = app {
            let handled = match message {
                5 => {
                    app.layout();
                    true
                }
                0x111 => {
                    if let Err(error) = app.command(wparam as u16, (wparam >> 16) as u16) {
                        app.text(LOG, &error.to_string());
                    }
                    true
                }
                0x113 => {
                    app.poll();
                    true
                }
                0x233 => {
                    // SAFETY: WM_DROPFILES transfers a valid, owned HDROP to the receiving window.
                    let drop = unsafe { FileDrop::from_raw(wparam as Handle) };
                    if let Err(error) = app.dropped(drop) {
                        app.text(LOG, &error.to_string());
                    }
                    true
                }
                0x115 => {
                    let mut info = ScrollInfo {
                        size: size_of::<ScrollInfo>() as u32,
                        mask: 0x10,
                        min: 0,
                        max: 0,
                        page: 0,
                        position: 0,
                        track: 0,
                    };
                    // SAFETY: initialized SCROLLINFO storage receives the scrollbar thumb position.
                    unsafe {
                        GetScrollInfo(hwnd, 1, &mut info);
                    }
                    match wparam & 0xffff {
                        0 => app.scroll -= 32 * app.dpi / 96,
                        1 => app.scroll += 32 * app.dpi / 96,
                        2 => app.scroll -= 300 * app.dpi / 96,
                        3 => app.scroll += 300 * app.dpi / 96,
                        4 | 5 => app.scroll = info.track,
                        6 => app.scroll = 0,
                        7 => app.scroll = i32::MAX,
                        _ => {}
                    }
                    app.layout();
                    true
                }
                0x20a => {
                    let delta = (wparam >> 16) as u16 as i16;
                    app.scroll -= i32::from(delta) * 48 * app.dpi / 96 / 120;
                    app.layout();
                    true
                }
                0x24 => {
                    // SAFETY: WM_GETMINMAXINFO supplies a writable MINMAXINFO for the duration of this message.
                    let info = unsafe { &mut *(lparam as *mut MinMax) };
                    info.min_track = Point {
                        x: 640 * app.dpi / 96,
                        y: 360 * app.dpi / 96,
                    };
                    true
                }
                0x2e0 => {
                    let dpi = (wparam & 0xffff) as i32;
                    if let (Ok(normal), Ok(title)) =
                        (Font::new(15, 400, dpi), Font::new(28, 600, dpi))
                    {
                        for (id, hwnd) in &app.controls {
                            let font = if *id == TITLE { title.0 } else { normal.0 };
                            // SAFETY: fonts remain owned by App after replacement and every child is live.
                            unsafe {
                                SendMessageW(*hwnd, 0x30, font as usize, 1);
                            }
                        }
                        app.normal = normal;
                        app.title = title;
                        app.dpi = dpi;
                    }
                    // SAFETY: WM_DPICHANGED supplies a live suggested rectangle.
                    let rect = unsafe { &*(lparam as *const Rect) };
                    // SAFETY: applies the suggested rectangle to our window without activating/reordering it.
                    unsafe {
                        SetWindowPos(
                            hwnd,
                            ptr::null_mut(),
                            rect.left,
                            rect.top,
                            rect.right - rect.left,
                            rect.bottom - rect.top,
                            0x14,
                        );
                    }
                    app.layout();
                    true
                }
                _ => false,
            };
            *state.app.borrow_mut() = Some(app);
            if handled {
                return 0;
            }
        }
    }
    // SAFETY: forwards unhandled messages and their unchanged parameters to the system window procedure.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

fn window(input: Option<PathBuf>) -> Result<()> {
    let state = Box::new(WindowState {
        app: RefCell::new(None),
    });
    let class_name = wide_str("MediaConvertor.NativeWindow");
    let title = wide_str("MediaConvertor — конвертер файлов");
    // SAFETY: null asks for this executable's module handle; no ownership is transferred.
    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    // SAFETY: icon ordinal 101 belongs to this module; cursor/brush IDs select shared system resources.
    let (icon, cursor, brush) = unsafe {
        (
            LoadIconW(instance, 101usize as *const u16),
            LoadCursorW(ptr::null_mut(), 32512usize as *const u16),
            GetSysColorBrush(5),
        )
    };
    let class = WindowClass {
        size: size_of::<WindowClass>() as u32,
        style: 3,
        proc: Some(window_proc),
        class_extra: 0,
        window_extra: 0,
        instance,
        icon,
        cursor,
        background: brush,
        menu: ptr::null(),
        class_name: class_name.as_ptr(),
        small_icon: icon,
    };
    // SAFETY: class and class-name storage are valid; callback has the Windows ABI.
    if unsafe { RegisterClassExW(&class) } == 0 {
        return Err(last_error("RegisterClassExW"));
    }
    let controls = CommonControls {
        size: size_of::<CommonControls>() as u32,
        classes: 0x20,
    };
    // SAFETY: initialized common-control registration structure matches its declared size.
    if unsafe { InitCommonControlsEx(&controls) } == 0 {
        return Err(last_error("InitCommonControlsEx"));
    }
    // SAFETY: get a screen DC, read its system DPI, then release it exactly once.
    let dpi = unsafe {
        let dc = GetDC(ptr::null_mut());
        let dpi = GetDeviceCaps(dc, 88);
        ReleaseDC(ptr::null_mut(), dc);
        dpi.max(96)
    };
    let mut area = Rect {
        left: 0,
        top: 0,
        right: 1280,
        bottom: 900,
    };
    // SAFETY: SPI_GETWORKAREA writes a RECT and takes no other pointer-dependent options.
    unsafe {
        SystemParametersInfoW(0x30, 0, &mut area as *mut _ as *mut _, 0);
    }
    let width = (900 * dpi / 96).min(area.right - area.left - 32);
    let height = (795 * dpi / 96).min(area.bottom - area.top - 32);
    // SAFETY: state stays boxed until after DestroyWindow; all strings and handles are valid during creation.
    let hwnd = unsafe {
        CreateWindowExW(
            0x10000,
            class_name.as_ptr(),
            title.as_ptr(),
            0x00cf_0000 | 0x0020_0000 | 0x0200_0000,
            area.left + (area.right - area.left - width) / 2,
            area.top + (area.bottom - area.top - height) / 2,
            width,
            height,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            (&*state as *const WindowState).cast_mut().cast(),
        )
    };
    if hwnd.is_null() {
        return Err(last_error("CreateWindowExW"));
    }
    let result = (|| {
        let mut app = App::new(hwnd, dpi)?;
        if let Some(path) = input {
            app.select(path);
        }
        *state.app.borrow_mut() = Some(app);
        let focus = state
            .app
            .borrow()
            .as_ref()
            .map_or(ptr::null_mut(), |a| a.control(PICK));
        // SAFETY: hwnd and its controls are initialized and owned by this thread.
        unsafe {
            ShowWindow(hwnd, 1);
            UpdateWindow(hwnd);
            SetFocus(focus);
        }
        // SAFETY: timer has no callback; it posts WM_TIMER handled by our message loop.
        if unsafe { SetTimer(hwnd, 1, 75, 0) } == 0 {
            return Err(last_error("SetTimer"));
        }
        let mut message = Msg::default();
        loop {
            // SAFETY: message points to initialized MSG storage; null hwnd pumps this thread's windows.
            let status = unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) };
            if status == 0 {
                break;
            }
            if status < 0 {
                return Err(last_error("GetMessageW"));
            }
            // SAFETY: all APIs use the MSG just filled by GetMessageW; dialog navigation handles Tab/Enter.
            unsafe {
                if IsDialogMessageW(hwnd, &mut message) == 0 {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
        if message.wparam != 0 {
            return Err(Error::invalid("внутренняя ошибка окна"));
        }
        Ok(())
    })();
    // SAFETY: closing a live/already-closed window and its timer is harmless; state is still boxed here.
    unsafe {
        KillTimer(hwnd, 1);
        DestroyWindow(hwnd);
    }
    // Join conversion/cancel its worker before releasing WindowState and its fonts.
    state.app.borrow_mut().take();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gui_abi_layout_matches_windows_x64() {
        assert_eq!(size_of::<WindowClass>(), 80);
        assert_eq!(size_of::<Msg>(), 48);
        assert_eq!(size_of::<OpenFilename>(), 152);
        assert_eq!(size_of::<CreateStruct>(), 80);
        assert_eq!(size_of::<ScrollInfo>(), 28);
    }
    #[test]
    fn dropped_filenames_preserve_utf16_and_multi_selection_is_explicit() {
        fn make_drop(paths: &[&str]) -> FileDrop {
            let mut data = vec![0u8; 20];
            data[..4].copy_from_slice(&20u32.to_le_bytes());
            data[16..20].copy_from_slice(&1u32.to_le_bytes());
            for path in paths {
                for code in path.encode_utf16().chain(Some(0)) {
                    data.extend_from_slice(&code.to_le_bytes());
                }
            }
            data.extend_from_slice(&[0, 0]);
            // SAFETY: allocates a zeroed movable block large enough for DROPFILES and its double-NUL filename list.
            let handle = unsafe { GlobalAlloc(0x42, data.len()) };
            assert!(!handle.is_null());
            // SAFETY: the freshly allocated global block can be locked and written for data.len() bytes.
            let pointer = unsafe { GlobalLock(handle) };
            assert!(!pointer.is_null());
            // SAFETY: source and global block are disjoint; their byte length was checked by the allocation.
            unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), pointer.cast(), data.len());
                GlobalUnlock(handle);
            }
            // SAFETY: the initialized HDROP is now exclusively owned by FileDrop, which calls DragFinish.
            unsafe { FileDrop::from_raw(handle) }
        }
        let path = "C:\\Фото с пробелами\\картинка 🚀.png";
        assert_eq!(make_drop(&[path]).path().unwrap(), PathBuf::from(path));
        assert!(make_drop(&["C:\\a.png", "C:\\b.png"]).path().is_err());
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        unsafe fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
        unsafe fn GlobalLock(handle: Handle) -> Handle;
        unsafe fn GlobalUnlock(handle: Handle) -> i32;
    }
}
