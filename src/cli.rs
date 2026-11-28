//! Console and private worker commands share the desktop conversion engine.

use crate::{
    catalog,
    convert::{self, Options, Request},
    error::{Error, Result},
};
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};

const HELP: &str = "MediaConvertor — офлайн-конвертер Windows 10/11\n\n\
  mc-console list <путь или имя.расширение>\n\
  mc-console convert <файл> --to <формат> [параметры]\n\
  mc-console catalog [--markdown]\n\
  mc-console install-menu [--exe <mediaconvertor.exe>]\n\
  mc-console uninstall-menu\n\n\
Параметры convert:\n\
  --output-dir <папка>   существующая папка; по умолчанию рядом с исходником\n\
  --frame <1..>         страница/кадр изображения (по умолчанию 1)\n\
  --quality <1..100>    качество JPG (по умолчанию 90)\n\
  --background <RRGGBB> фон JPG/BMP/GIF (по умолчанию FFFFFF)\n\
  --timeout <1..3600>   тайм-аут в секундах (по умолчанию 120)\n\n\
Оригинал и существующие результаты не перезаписываются.\n\
Для графического интерфейса запустите mediaconvertor.exe или перетащите файл на него.\n";

fn string(value: &OsStr) -> Result<&str> {
    value
        .to_str()
        .ok_or_else(|| Error::invalid("параметр должен быть текстом Unicode"))
}
fn number<T: std::str::FromStr>(value: &OsStr) -> Result<T> {
    string(value)?
        .parse()
        .map_err(|_| Error::invalid("неверное числовое значение параметра"))
}

pub(crate) fn background(value: &str) -> Result<[u8; 3]> {
    let value = value.strip_prefix('#').unwrap_or(value);
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::invalid("цвет фона: шесть hex-цифр, например FFFFFF"));
    }
    let mut result = [0; 3];
    for (index, item) in result.iter_mut().enumerate() {
        *item = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
            .map_err(|_| Error::invalid("неверный цвет фона"))?;
    }
    Ok(result)
}

pub(crate) fn run(args: Vec<OsString>) -> Result<()> {
    let Some(command) = args.first() else {
        print!("{HELP}");
        return Ok(());
    };
    match string(command)? {
        "--help" | "-h" | "help" => {
            print!("{HELP}");
            Ok(())
        }
        "--version" | "-V" => {
            println!("MediaConvertor {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--worker" => worker(&args[1..]),
        "convert" => {
            let request = parse_request(&args[1..])?;
            let result = convert::run(&request, &AtomicBool::new(false))?;
            println!("{}", result.output.display());
            eprintln!("{}", result.warning);
            Ok(())
        }
        "list" => {
            if args.len() != 2 {
                return Err(Error::invalid("list: укажите файл или имя.расширение"));
            }
            let source = catalog::identify(Path::new(&args[1]))?;
            let targets = catalog::targets(&source);
            if targets.is_empty() {
                println!(
                    "{}: доступных конвертаций нет; см. DOWNLOADS.md",
                    source.name
                );
            }
            for spec in targets {
                println!(
                    "{} -> {} [{}]",
                    spec.source.name,
                    spec.target.name,
                    spec.backend.map_or("", |b| b.label())
                );
            }
            Ok(())
        }
        "catalog" => {
            let markdown = args.len() == 2 && args[1] == "--markdown";
            if args.len() > 1 && !markdown {
                return Err(Error::invalid("catalog: поддерживается только --markdown"));
            }
            if markdown {
                println!(
                    "# Реестр конвертаций\n\nСоздан командой `mc-console catalog --markdown` из `FILE_CONVERSIONS.md`. `implemented` означает реализованный backend; результаты проверок и ограничения — в `TESTING.md`. Отложенные пары не предлагаются в списке конвертации.\n\n| Источник | Результат | Статус | Backend / причина |\n|---|---|---|---|"
                );
            }
            for spec in catalog::all() {
                let status = if spec.available() {
                    "implemented"
                } else {
                    "planned"
                };
                let backend = spec.backend.map_or(spec.reason(), |b| b.label());
                if markdown {
                    println!(
                        "| {} | {} | {status} | {backend} |",
                        spec.source.key(),
                        spec.target.key()
                    );
                } else {
                    println!(
                        "{}\t{}\t{status}\t{backend}",
                        spec.source.key(),
                        spec.target.key()
                    );
                }
            }
            Ok(())
        }
        "install-menu" => {
            #[cfg(windows)]
            {
                let path = if args.len() == 3 && args[1] == "--exe" {
                    PathBuf::from(&args[2])
                } else if args.len() == 1 {
                    let current = std::env::current_exe()
                        .map_err(|e| Error::io("не найдено приложение", Path::new("."), e))?;
                    current.with_file_name("mediaconvertor.exe")
                } else {
                    return Err(Error::invalid("install-menu [--exe <mediaconvertor.exe>]"));
                };
                crate::windows::install_menu(&path)?;
                println!(
                    "Подменю «Конвертировать в MediaConvertor…» добавлено: конвертация с прогрессом и отменой."
                );
                Ok(())
            }
            #[cfg(not(windows))]
            {
                Err(Error::Unavailable("нужна Windows 10/11".into()))
            }
        }
        "uninstall-menu" => {
            if args.len() != 1 {
                return Err(Error::invalid("uninstall-menu не принимает параметры"));
            }
            #[cfg(windows)]
            {
                crate::windows::uninstall_menu()?;
                println!("Пункт MediaConvertor удалён из контекстного меню.");
                Ok(())
            }
            #[cfg(not(windows))]
            {
                Err(Error::Unavailable("нужна Windows 10/11".into()))
            }
        }
        _ => Err(Error::invalid("неизвестная команда; используйте --help")),
    }
}

fn parse_request(args: &[OsString]) -> Result<Request> {
    let Some(input) = args.first() else {
        return Err(Error::invalid("укажите исходный файл"));
    };
    let mut request = Request {
        input: PathBuf::from(input),
        target: String::new(),
        directory: None,
        options: Options::default(),
        timeout: Duration::from_secs(120),
    };
    let (values, remainder) = args[1..].as_chunks::<2>();
    let mut seen = std::collections::BTreeSet::new();
    for pair in values {
        let name = string(&pair[0])?;
        if !seen.insert(name) {
            return Err(Error::invalid(format!("параметр {name} указан повторно")));
        }
        match name {
            "--to" => request.target = string(&pair[1])?.to_owned(),
            "--output-dir" => request.directory = Some(PathBuf::from(&pair[1])),
            "--frame" => request.options.frame = number(&pair[1])?,
            "--quality" => request.options.quality = number(&pair[1])?,
            "--background" => request.options.background = background(string(&pair[1])?)?,
            "--timeout" => {
                let seconds: u64 = number(&pair[1])?;
                if !(1..=3600).contains(&seconds) {
                    return Err(Error::invalid("тайм-аут: 1–3600 секунд"));
                }
                request.timeout = Duration::from_secs(seconds);
            }
            _ => return Err(Error::invalid(format!("неизвестный параметр {name}"))),
        }
    }
    if !remainder.is_empty() {
        return Err(Error::invalid("у параметра нет значения"));
    }
    if request.target.is_empty() {
        return Err(Error::invalid("укажите --to <формат>"));
    }
    convert::validate_options(&request.options)?;
    Ok(request)
}

fn worker(args: &[OsString]) -> Result<()> {
    #[cfg(windows)]
    crate::windows::suppress_worker_error_dialogs();
    if args.len() != 8 {
        return Err(Error::invalid(
            "внутренний обработчик: неверное число аргументов",
        ));
    }
    let gate = Path::new(&args[6]);
    if gate.parent() != Path::new(&args[2]).parent() {
        return Err(Error::invalid("неверный путь запуска обработчика"));
    }
    let start = std::time::Instant::now();
    while !gate.is_file() {
        if start.elapsed() > Duration::from_secs(10) {
            return Err(Error::Timeout);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let options = Options {
        frame: number(&args[3])?,
        quality: number(&args[4])?,
        background: background(string(&args[5])?)?,
    };
    convert::worker(
        Path::new(&args[0]),
        string(&args[1])?,
        Path::new(&args[2]),
        &options,
        Path::new(&args[7]),
    )
}

pub(crate) fn shell_convert(args: &[OsString]) -> i32 {
    let result = (|| {
        if args.len() != 2 {
            return Err(Error::invalid("--shell-convert <формат> <файл>"));
        }
        let request = Request {
            input: PathBuf::from(&args[1]),
            target: string(&args[0])?.to_owned(),
            directory: None,
            options: Options::default(),
            timeout: Duration::from_secs(1800),
        };
        #[cfg(windows)]
        let result = crate::windows::shell_progress(&request);
        #[cfg(not(windows))]
        let result = convert::run(&request, &AtomicBool::new(false));
        result.map(|_| ())
    })();
    if matches!(&result, Err(Error::Cancelled)) {
        return 0;
    }
    if let Err(error) = result {
        // Failures use a sibling report; cancellation and completion do not open extra dialogs.
        if let Some(input) = args.get(1) {
            let input = Path::new(input);
            if let (Some(parent), Some(name)) = (input.parent(), input.file_name()) {
                use std::io::Write;
                for index in 0..100 {
                    let mut name = name.to_os_string();
                    name.push(format!(".mediaconvertor-error-{index}.txt"));
                    let path = parent.join(name);
                    match std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&path)
                    {
                        Ok(mut file) => {
                            let _ = writeln!(file, "MediaConvertor\n{error}");
                            break;
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                        Err(_) => break,
                    }
                }
            }
        }
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }
    #[test]
    fn command_line_rejects_missing_repeated_and_invalid_options() {
        for input in [
            vec!["a.csv"],
            vec!["a.csv", "--to"],
            vec!["a.csv", "--to", "json", "--frame", "0"],
            vec!["a.csv", "--to", "json", "--to", "xml"],
            vec!["a.csv", "--to", "json", "--timeout", "0"],
        ] {
            assert!(parse_request(&args(&input)).is_err());
        }
        assert_eq!(background("#00aAFF").unwrap(), [0, 170, 255]);
        assert!(background("белый").is_err());
    }
}
