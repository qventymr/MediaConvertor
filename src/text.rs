//! Text export never interprets input as markup, macros, or executable content.

use crate::error::{Error, Result};
use std::fmt::Write as _;

pub(crate) fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn convert(input: &str, target: &str) -> Result<String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    if input.is_empty()
        || input
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n' | '\t'))
    {
        return Err(Error::invalid(
            "ожидается непустой текст UTF-8 без бинарных управляющих символов",
        ));
    }
    match target {
        "HTML" => Ok(format!(
            "<!doctype html>\n<html lang=\"ru\"><head><meta charset=\"utf-8\"><title>Текст</title></head><body><pre>{}</pre></body></html>\n",
            escape_html(input)
        )),
        "RTF" => {
            let mut output =
                String::from("{\\rtf1\\ansi\\deff0\\uc1{\\fonttbl{\\f0 Segoe UI;}}\\f0\\fs22 ");
            let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
            for code in normalized.encode_utf16() {
                match code {
                    10 => output.push_str("\\par\n"),
                    9 => output.push_str("\\tab "),
                    92 | 123 | 125 => {
                        output.push('\\');
                        output.push(char::from_u32(u32::from(code)).unwrap_or('?'));
                    }
                    32..=126 => output.push(char::from_u32(u32::from(code)).unwrap_or('?')),
                    _ => {
                        let signed = i16::from_ne_bytes(code.to_ne_bytes());
                        let _ = write!(output, "\\u{signed}?");
                    }
                }
            }
            output.push_str("}\n");
            Ok(output)
        }
        _ => Err(Error::Unsupported(target.into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_is_inert_text_and_rtf_encodes_unicode() {
        let html = convert("<script>alert('&')</script>", "HTML").unwrap();
        assert!(html.contains("&lt;script&gt;alert(&#39;&amp;&#39;)&lt;/script&gt;"));
        assert!(!html.contains("<script>"));
        let rtf = convert("Я🚀 {x}\\\n\t", "RTF").unwrap();
        assert!(rtf.contains("\\u1071?\\u-10179?\\u-8576?"));
        assert!(rtf.contains("\\{x\\}\\\\\\par"));
        assert!(convert("", "HTML").is_err());
        assert!(convert("a\0b", "RTF").is_err());
    }
}
