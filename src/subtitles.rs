//! Strict plain-text subtitle conversion; unsupported styling is rejected.

use crate::error::{Error, Result};
use std::fmt::Write as _;

#[derive(Debug, PartialEq)]
struct Cue {
    start: u64,
    end: u64,
    text: String,
}

pub(crate) fn convert(input: &str, source: &str, target: &str) -> Result<String> {
    let input = input
        .strip_prefix('\u{feff}')
        .unwrap_or(input)
        .replace("\r\n", "\n");
    if input.contains('\r') || input.contains('\0') {
        return Err(Error::invalid(
            "неверные переводы строк/нулевые байты субтитров",
        ));
    }
    let cues = if source == "LRC" {
        parse_lrc(&input)?
    } else {
        parse_cues(&input, source)?
    };
    let mut output = String::new();
    if target == "VTT" {
        output.push_str("WEBVTT\n\n");
    }
    for (index, cue) in cues.iter().enumerate() {
        match target {
            "TXT" => {
                output.push_str(&cue.text);
                output.push('\n');
            }
            "SRT" => {
                let _ = writeln!(
                    output,
                    "{}\n{} --> {}\n{}\n",
                    index + 1,
                    timestamp(cue.start, ','),
                    timestamp(cue.end, ','),
                    cue.text
                );
            }
            "VTT" => {
                let _ = writeln!(
                    output,
                    "{} --> {}\n{}\n",
                    timestamp(cue.start, '.'),
                    timestamp(cue.end, '.'),
                    cue.text
                );
            }
            _ => return Err(Error::Unsupported(target.into())),
        }
    }
    Ok(output)
}

fn plain(text: &str) -> Result<()> {
    if text.trim().is_empty() || text.contains(['<', '>', '{', '}', '\0']) || text.contains("\\N") {
        return Err(Error::invalid(
            "поддерживаются только непустые текстовые субтитры без HTML/ASS-разметки",
        ));
    }
    Ok(())
}

fn parse_time(value: &str, separator: char, short: bool) -> Result<u64> {
    let (hms, fraction) = value
        .split_once(separator)
        .ok_or_else(|| Error::invalid("ожидаются миллисекунды в метке времени"))?;
    if fraction.len() != 3 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::invalid("нужно ровно три цифры миллисекунд"));
    }
    let parts: Vec<_> = hms.split(':').collect();
    if parts.len() != 3 && !(short && parts.len() == 2) {
        return Err(Error::invalid("ожидается HH:MM:SS.mmm (SRT: запятая)"));
    }
    if parts
        .iter()
        .any(|s| s.len() < 2 || !s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::invalid("неверная метка времени"));
    }
    let parse = |s: &str| {
        s.parse::<u64>()
            .map_err(|_| Error::invalid("слишком большая метка времени"))
    };
    let (hours, minutes, seconds) = if parts.len() == 3 {
        (parse(parts[0])?, parse(parts[1])?, parse(parts[2])?)
    } else {
        (0, parse(parts[0])?, parse(parts[1])?)
    };
    if hours > 999 || minutes >= 60 || seconds >= 60 {
        return Err(Error::invalid("метка времени вне диапазона"));
    }
    Ok((hours * 3600 + minutes * 60 + seconds) * 1000 + parse(fraction)?)
}

fn timestamp(ms: u64, separator: char) -> String {
    format!(
        "{:02}:{:02}:{:02}{separator}{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

fn parse_cues(input: &str, source: &str) -> Result<Vec<Cue>> {
    let body = if source == "VTT" {
        input.strip_prefix("WEBVTT\n\n").ok_or_else(|| {
            Error::invalid(
                "ожидается WEBVTT и пустая строка; метаданные заголовка не поддерживаются",
            )
        })?
    } else if source == "SRT" {
        input
    } else {
        return Err(Error::Unsupported(source.into()));
    };
    let mut cues: Vec<Cue> = Vec::new();
    for block in body.split("\n\n").filter(|block| !block.trim().is_empty()) {
        if cues.len() >= 50_000 {
            return Err(Error::Limit("число субтитров".into()));
        }
        let mut lines = block.trim_matches('\n').lines();
        let first = lines
            .next()
            .ok_or_else(|| Error::invalid("нет метки времени"))?;
        let times = if source == "SRT" {
            if first.parse::<u32>().is_err() {
                return Err(Error::invalid("SRT: ожидается числовой номер субтитра"));
            }
            lines
                .next()
                .ok_or_else(|| Error::invalid("нет метки времени SRT"))?
        } else {
            // Arbitrary WebVTT cue identifiers would be lost in SRT, so this subset disallows them.
            first
        };
        let (start, end) = times.split_once(" --> ").ok_or_else(|| {
            Error::invalid("ожидается start --> end, без дополнительных настроек")
        })?;
        let separator = if source == "SRT" { ',' } else { '.' };
        let start = parse_time(start, separator, source == "VTT")?;
        let end = parse_time(end, separator, source == "VTT")?;
        if end <= start || cues.last().is_some_and(|previous| previous.start > start) {
            return Err(Error::invalid("неверный порядок/длительность субтитров"));
        }
        let text = lines.collect::<Vec<_>>().join("\n");
        plain(&text)?;
        cues.push(Cue { start, end, text });
    }
    if cues.is_empty() {
        return Err(Error::invalid("нет субтитров"));
    }
    Ok(cues)
}

fn parse_lrc(input: &str) -> Result<Vec<Cue>> {
    let mut cues: Vec<Cue> = Vec::new();
    for line in input.lines().filter(|s| !s.trim().is_empty()) {
        if cues.len() >= 50_000 {
            return Err(Error::Limit("число строк LRC".into()));
        }
        let (time, text) = line
            .strip_prefix('[')
            .and_then(|s| s.split_once(']'))
            .ok_or_else(|| Error::invalid("LRC: ожидается [mm:ss.xx]текст"))?;
        let (hms, fraction) = time
            .split_once('.')
            .ok_or_else(|| Error::invalid("LRC: нужна дробная часть секунды"))?;
        if fraction.is_empty()
            || fraction.len() > 3
            || !fraction.bytes().all(|b| b.is_ascii_digit())
            || hms.matches(':').count() != 1
        {
            return Err(Error::invalid(
                "LRC: ожидается [mm:ss.xx]текст; metadata/offset/multi-tag не поддерживаются",
            ));
        }
        let time = format!("{hms}.{fraction:0<3}");
        let start = parse_time(&time, '.', true)?;
        plain(text)?;
        if text.starts_with('[') {
            return Err(Error::invalid(
                "LRC: несколько меток на строке не поддерживаются",
            ));
        }
        if let Some(previous) = cues.last_mut() {
            if start <= previous.start {
                return Err(Error::invalid("метки LRC должны возрастать"));
            }
            previous.end = start;
        }
        cues.push(Cue {
            start,
            end: start + 5000,
            text: text.to_owned(),
        });
    }
    if cues.is_empty() {
        return Err(Error::invalid("нет строк LRC"));
    }
    Ok(cues)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SRT: &str = "1\n00:00:01,250 --> 00:00:03,500\nПривет\nмир\n\n2\n00:01:00,000 --> 00:01:01,001\nВторая строка\n\n";
    #[test]
    fn srt_vtt_preserve_times_and_multiline_unicode() {
        let vtt = convert(SRT, "SRT", "VTT").unwrap();
        assert!(vtt.starts_with("WEBVTT\n\n00:00:01.250 --> 00:00:03.500\n"));
        assert_eq!(convert(&vtt, "VTT", "SRT").unwrap(), SRT);
        assert_eq!(
            convert(SRT, "SRT", "TXT").unwrap(),
            "Привет\nмир\nВторая строка\n"
        );
    }
    #[test]
    fn lrc_has_explicit_final_five_second_duration() {
        let result = convert("[00:01.25]One\n[00:03.50]Два", "LRC", "SRT").unwrap();
        assert_eq!(
            result,
            "1\n00:00:01,250 --> 00:00:03,500\nOne\n\n2\n00:00:03,500 --> 00:00:08,500\nДва\n\n"
        );
    }
    #[test]
    fn invalid_times_styles_and_external_vtt_features_are_rejected() {
        for input in [
            "",
            "1\n00:00:02,000 --> 00:00:01,000\nx",
            "1\n00:61:00,000 --> 01:00:00,000\nx",
            "1\n00:00:01,000 --> 00:00:02,000\n<b>x</b>",
        ] {
            assert!(convert(input, "SRT", "VTT").is_err());
        }
        assert!(convert("WEBVTT\n\nSTYLE\n::cue {}", "VTT", "SRT").is_err());
        assert!(convert("[ar:Artist]\n[00:00.00]hi", "LRC", "TXT").is_err());
    }
}
