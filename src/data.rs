//! Bounded, dependency-free data conversion with explicit type semantics.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::error::{Error, Result};

const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 250_000;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

pub(crate) fn convert(input: &str, source: &str, target: &str) -> Result<String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let value = match source {
        "JSON" => parse_json(input)?,
        "JSONL" => {
            let mut values = Vec::new();
            for (index, line) in input.lines().enumerate() {
                if line.trim().is_empty() {
                    return Err(Error::invalid(format!(
                        "JSONL: пустая строка {}",
                        index + 1
                    )));
                }
                if values.len() >= MAX_NODES {
                    return Err(Error::Limit("слишком много записей JSONL".into()));
                }
                values
                    .push(parse_json(line).map_err(|e| {
                        Error::invalid(format!("JSONL, строка {}: {e}", index + 1))
                    })?);
            }
            if values.is_empty() {
                return Err(Error::invalid("пустой JSONL"));
            }
            Value::Array(values)
        }
        "CSV" => table_value(parse_delimited(input, ',')?)?,
        "TSV" => table_value(parse_delimited(input, '\t')?)?,
        "INI" => parse_ini(input)?,
        "XML" => parse_xml(input)?,
        _ => return Err(Error::Unsupported(source.into())),
    };
    let mut output = String::new();
    match target {
        "JSON" => {
            write_json(&value, &mut output);
            output.push('\n');
        }
        "JSONL" => {
            let Value::Array(values) = &value else {
                return Err(Error::invalid("JSON→JSONL: ожидается массив записей"));
            };
            if values.is_empty() {
                return Err(Error::invalid("пустой массив не представим непустым JSONL"));
            }
            for value in values {
                write_json(value, &mut output);
                output.push('\n');
            }
        }
        "CSV" | "TSV" => {
            let rows = value_table(&value)?;
            write_delimited(&rows, if target == "CSV" { ',' } else { '\t' }, &mut output);
        }
        "XML" => {
            output.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mc-data version=\"1\">");
            write_xml(&value, &mut output)?;
            output.push_str("</mc-data>\n");
        }
        "HTML" => {
            let rows = value_table(&value)?;
            output.push_str("<!doctype html>\n<html lang=\"ru\"><meta charset=\"utf-8\"><title>Таблица</title><table>\n");
            for (index, row) in rows.iter().enumerate() {
                output.push_str("<tr>");
                let tag = if index == 0 { "th" } else { "td" };
                for cell in row {
                    let _ = write!(output, "<{tag}>{}</{tag}>", crate::text::escape_html(cell));
                }
                output.push_str("</tr>\n");
            }
            output.push_str("</table></html>\n");
        }
        _ => return Err(Error::Unsupported(target.into())),
    }
    Ok(output)
}

pub(crate) fn parse_json(input: &str) -> Result<Value> {
    let mut parser = JsonParser {
        input: input.as_bytes(),
        pos: 0,
        nodes: 0,
    };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.pos != parser.input.len() {
        return Err(parser.error("лишние данные после JSON"));
    }
    Ok(value)
}

struct JsonParser<'a> {
    input: &'a [u8],
    pos: usize,
    nodes: usize,
}

impl JsonParser<'_> {
    fn error(&self, message: &str) -> Error {
        Error::invalid(format!("JSON, байт {}: {message}", self.pos))
    }
    fn whitespace(&mut self) {
        while self
            .input
            .get(self.pos)
            .is_some_and(|c| matches!(c, b' ' | b'\r' | b'\n' | b'\t'))
        {
            self.pos += 1;
        }
    }
    fn consume(&mut self, byte: u8) -> bool {
        if self.input.get(self.pos) == Some(&byte) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        self.nodes += 1;
        if depth > MAX_DEPTH || self.nodes > MAX_NODES {
            return Err(Error::Limit("глубина/число элементов JSON".into()));
        }
        self.whitespace();
        match self.input.get(self.pos) {
            Some(b'n') => {
                self.literal(b"null")?;
                Ok(Value::Null)
            }
            Some(b't') => {
                self.literal(b"true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.literal(b"false")?;
                Ok(Value::Bool(false))
            }
            Some(b'"') => Ok(Value::String(self.string()?)),
            Some(b'[') => {
                self.pos += 1;
                let mut values = Vec::new();
                self.whitespace();
                if self.consume(b']') {
                    return Ok(Value::Array(values));
                }
                loop {
                    values.push(self.value(depth + 1)?);
                    self.whitespace();
                    if self.consume(b']') {
                        break;
                    }
                    if !self.consume(b',') {
                        return Err(self.error("ожидается ',' или ']'"));
                    }
                }
                Ok(Value::Array(values))
            }
            Some(b'{') => {
                self.pos += 1;
                let mut members = Vec::new();
                let mut keys = BTreeSet::new();
                self.whitespace();
                if self.consume(b'}') {
                    return Ok(Value::Object(members));
                }
                loop {
                    self.whitespace();
                    let key = self.string()?;
                    if !keys.insert(key.clone()) {
                        return Err(self.error("повторяющийся ключ"));
                    }
                    self.whitespace();
                    if !self.consume(b':') {
                        return Err(self.error("ожидается ':'"));
                    }
                    members.push((key, self.value(depth + 1)?));
                    self.whitespace();
                    if self.consume(b'}') {
                        break;
                    }
                    if !self.consume(b',') {
                        return Err(self.error("ожидается ',' или '}'"));
                    }
                }
                Ok(Value::Object(members))
            }
            Some(b'-' | b'0'..=b'9') => Ok(Value::Number(self.number()?)),
            _ => Err(self.error("ожидается JSON-значение")),
        }
    }
    fn literal(&mut self, bytes: &[u8]) -> Result<()> {
        if self.input.get(self.pos..self.pos + bytes.len()) != Some(bytes) {
            return Err(self.error("неверное значение"));
        }
        self.pos += bytes.len();
        Ok(())
    }
    fn number(&mut self) -> Result<String> {
        let start = self.pos;
        self.consume(b'-');
        if !self.consume(b'0') {
            if !self
                .input
                .get(self.pos)
                .is_some_and(|b| matches!(b, b'1'..=b'9'))
            {
                return Err(self.error("неверное число"));
            }
            self.digits();
        }
        if self.consume(b'.') {
            let start_digits = self.pos;
            self.digits();
            if self.pos == start_digits {
                return Err(self.error("нет цифр после точки"));
            }
        }
        if self.consume(b'e') || self.consume(b'E') {
            if !self.consume(b'+') {
                self.consume(b'-');
            }
            let start_digits = self.pos;
            self.digits();
            if self.pos == start_digits {
                return Err(self.error("нет цифр экспоненты"));
            }
        }
        Ok(String::from_utf8_lossy(&self.input[start..self.pos]).into_owned())
    }
    fn digits(&mut self) {
        while self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
            self.pos += 1;
        }
    }
    fn hex4(&mut self) -> Result<u16> {
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = self
                .input
                .get(self.pos)
                .copied()
                .and_then(|b| char::from(b).to_digit(16))
                .ok_or_else(|| self.error("неверная Unicode-последовательность"))?;
            value = (value << 4) | digit as u16;
            self.pos += 1;
        }
        Ok(value)
    }
    fn string(&mut self) -> Result<String> {
        if !self.consume(b'"') {
            return Err(self.error("ожидается строка в кавычках"));
        }
        let mut output = Vec::new();
        loop {
            let byte = self
                .input
                .get(self.pos)
                .copied()
                .ok_or_else(|| self.error("незавершённая строка"))?;
            self.pos += 1;
            match byte {
                b'"' => return String::from_utf8(output).map_err(|_| self.error("неверный UTF-8")),
                b'\\' => {
                    let escaped = self
                        .input
                        .get(self.pos)
                        .copied()
                        .ok_or_else(|| self.error("незавершённая escape-последовательность"))?;
                    self.pos += 1;
                    match escaped {
                        b'"' | b'\\' | b'/' => output.push(escaped),
                        b'b' => output.push(8),
                        b'f' => output.push(12),
                        b'n' => output.push(b'\n'),
                        b'r' => output.push(b'\r'),
                        b't' => output.push(b'\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xD800..=0xDBFF).contains(&first) {
                                if !self.consume(b'\\') || !self.consume(b'u') {
                                    return Err(self.error("нет младшего суррогата"));
                                }
                                let second = self.hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&second) {
                                    return Err(self.error("неверная суррогатная пара"));
                                }
                                0x10000 + ((u32::from(first) - 0xD800) << 10) + u32::from(second)
                                    - 0xDC00
                            } else {
                                u32::from(first)
                            };
                            let ch = char::from_u32(code)
                                .ok_or_else(|| self.error("неверная кодовая точка Unicode"))?;
                            let mut utf8 = [0; 4];
                            output.extend_from_slice(ch.encode_utf8(&mut utf8).as_bytes());
                        }
                        _ => return Err(self.error("неизвестная escape-последовательность")),
                    }
                }
                0..=31 => return Err(self.error("управляющий символ в строке")),
                _ => output.push(byte),
            }
        }
    }
}

fn quoted(value: &str, output: &mut String) {
    output.push('"');
    for ch in value.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            ch if ch < ' ' => {
                let _ = write!(output, "\\u{:04x}", u32::from(ch));
            }
            _ => output.push(ch),
        }
    }
    output.push('"');
}

pub(crate) fn write_json(value: &Value, output: &mut String) {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(b) => output.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => output.push_str(n),
        Value::String(s) => quoted(s, output),
        Value::Array(values) => {
            output.push('[');
            for (i, value) in values.iter().enumerate() {
                if i != 0 {
                    output.push(',');
                }
                write_json(value, output);
            }
            output.push(']');
        }
        Value::Object(members) => {
            output.push('{');
            for (i, (key, value)) in members.iter().enumerate() {
                if i != 0 {
                    output.push(',');
                }
                quoted(key, output);
                output.push(':');
                write_json(value, output);
            }
            output.push('}');
        }
    }
}

pub(crate) fn parse_delimited(input: &str, delimiter: char) -> Result<Vec<Vec<String>>> {
    if input.is_empty() {
        return Err(Error::invalid("пустая таблица"));
    }
    let mut chars = input.chars().peekable();
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut fields = 0;
    loop {
        let mut cell = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next() {
                    Some('"') if chars.peek() == Some(&'"') => {
                        chars.next();
                        cell.push('"');
                    }
                    Some('"') => break,
                    Some(ch) => cell.push(ch),
                    None => return Err(Error::invalid("незакрытые кавычки CSV/TSV")),
                }
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch == delimiter || ch == '\n' || ch == '\r' {
                    break;
                }
                if ch == '"' {
                    return Err(Error::invalid("кавычка в неэкранированной ячейке"));
                }
                cell.push(ch);
                chars.next();
            }
        }
        fields += 1;
        if fields > MAX_NODES {
            return Err(Error::Limit("число ячеек таблицы".into()));
        }
        row.push(cell);
        match chars.next() {
            Some(ch) if ch == delimiter => continue,
            Some('\r') => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
            }
            Some('\n') | None => {}
            _ => return Err(Error::invalid("данные после закрывающей кавычки CSV/TSV")),
        }
        rows.push(std::mem::take(&mut row));
        if chars.peek().is_none() {
            break;
        }
    }
    Ok(rows)
}

fn table_value(rows: Vec<Vec<String>>) -> Result<Value> {
    let mut iter = rows.into_iter();
    let headers = iter
        .next()
        .ok_or_else(|| Error::invalid("нет заголовков таблицы"))?;
    let unique: BTreeSet<_> = headers.iter().collect();
    if unique.len() != headers.len() || headers.iter().any(String::is_empty) {
        return Err(Error::invalid(
            "заголовки должны быть непустыми и уникальными",
        ));
    }
    let mut records = Vec::new();
    for (index, row) in iter.enumerate() {
        if row.len() != headers.len() {
            return Err(Error::invalid(format!(
                "строка {}: число ячеек не совпадает с заголовком",
                index + 2
            )));
        }
        records.push(Value::Object(
            headers
                .iter()
                .cloned()
                .zip(row.into_iter().map(Value::String))
                .collect(),
        ));
    }
    // An empty record set has no representable schema in JSON; reject rather than silently lose it.
    if records.is_empty() {
        return Err(Error::invalid(
            "таблица содержит только заголовки, без записей",
        ));
    }
    Ok(Value::Array(records))
}

fn value_table(value: &Value) -> Result<Vec<Vec<String>>> {
    let Value::Array(records) = value else {
        return Err(Error::invalid("для таблицы нужен массив объектов"));
    };
    let Some(Value::Object(first)) = records.first() else {
        return Err(Error::invalid("нужен непустой массив объектов"));
    };
    if first.is_empty() || first.iter().any(|(key, _)| key.is_empty()) {
        return Err(Error::invalid(
            "объект должен содержать непустые имена полей",
        ));
    }
    let headers: Vec<String> = first.iter().map(|(key, _)| key.clone()).collect();
    let mut rows = vec![headers];
    for record in records {
        let Value::Object(members) = record else {
            return Err(Error::invalid("каждая запись должна быть объектом"));
        };
        if members.len() != first.len() {
            return Err(Error::invalid("у записей разные поля"));
        }
        let mut row = Vec::with_capacity(first.len());
        for (key, _) in first {
            let Some((_, Value::String(s))) = members.iter().find(|(k, _)| k == key) else {
                return Err(Error::invalid(
                    "JSON→CSV: одинаковые поля со строковыми значениями; числа, null и вложенные значения не преобразуются неявно",
                ));
            };
            row.push(s.clone());
        }
        rows.push(row);
    }
    Ok(rows)
}

pub(crate) fn write_delimited(rows: &[Vec<String>], delimiter: char, output: &mut String) {
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i != 0 {
                output.push(delimiter);
            }
            if cell.contains([delimiter, '"', '\r', '\n']) {
                output.push('"');
                output.push_str(&cell.replace('"', "\"\""));
                output.push('"');
            } else {
                output.push_str(cell);
            }
        }
        output.push_str("\r\n");
    }
}

fn parse_ini(input: &str) -> Result<Value> {
    let mut root: Vec<(String, Value)> = Vec::new();
    let mut section: Option<usize> = None;
    let mut entries = 0;
    for (line_index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        entries += 1;
        if entries > MAX_NODES {
            return Err(Error::Limit("число полей INI".into()));
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim();
            if name.is_empty() || name.contains(['[', ']']) || root.iter().any(|(k, _)| k == name) {
                return Err(Error::invalid("пустая или повторяющаяся секция INI"));
            }
            root.push((name.to_owned(), Value::Object(Vec::new())));
            section = Some(root.len() - 1);
        } else {
            let (key, value) = line.split_once('=').ok_or_else(|| {
                Error::invalid(format!(
                    "INI, строка {}: ожидается key=value",
                    line_index + 1
                ))
            })?;
            let key = key.trim();
            if key.is_empty() {
                return Err(Error::invalid("пустой ключ INI"));
            }
            let members = if let Some(index) = section {
                match &mut root[index].1 {
                    Value::Object(m) => m,
                    _ => return Err(Error::invalid("неверная секция INI")),
                }
            } else {
                &mut root
            };
            if members.iter().any(|(k, _)| k == key) {
                return Err(Error::invalid("повторяющийся ключ INI"));
            }
            members.push((key.to_owned(), Value::String(value.trim().to_owned())));
        }
    }
    if root.is_empty() {
        return Err(Error::invalid("пустой INI"));
    }
    Ok(Value::Object(root))
}

fn xml_escape(s: &str) -> Result<String> {
    if s.chars().any(|ch| !matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')) {
        return Err(Error::invalid("строка содержит символы, запрещённые в XML 1.0"));
    }
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\r', "&#13;"))
}

fn write_xml(value: &Value, output: &mut String) -> Result<()> {
    match value {
        Value::Null => output.push_str("<null/>"),
        Value::Bool(b) => {
            let _ = write!(output, "<boolean>{b}</boolean>");
        }
        Value::Number(n) => {
            let _ = write!(output, "<number>{n}</number>");
        }
        Value::String(s) => {
            let _ = write!(output, "<string>{}</string>", xml_escape(s)?);
        }
        Value::Array(values) => {
            output.push_str("<array>");
            for v in values {
                write_xml(v, output)?;
            }
            output.push_str("</array>");
        }
        Value::Object(members) => {
            output.push_str("<object>");
            for (key, value) in members {
                let _ = write!(output, "<member><key>{}</key>", xml_escape(key)?);
                write_xml(value, output)?;
                output.push_str("</member>");
            }
            output.push_str("</object>");
        }
    }
    Ok(())
}

fn parse_xml(input: &str) -> Result<Value> {
    if input.contains("<!") || input.contains('\r') {
        return Err(Error::invalid(
            "XML: DTD, CDATA, комментарии и сырые CR не поддерживаются; используйте схему mc-data v1",
        ));
    }
    let mut parser = XmlParser {
        rest: input.trim(),
        nodes: 0,
    };
    if parser.rest.starts_with("<?xml") {
        parser.take("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")?;
    }
    parser.take("<mc-data version=\"1\">")?;
    let value = parser.value(0)?;
    parser.take("</mc-data>")?;
    if !parser.rest.trim().is_empty() {
        return Err(Error::invalid("лишние данные после XML"));
    }
    Ok(value)
}

struct XmlParser<'a> {
    rest: &'a str,
    nodes: usize,
}
impl XmlParser<'_> {
    fn take(&mut self, token: &str) -> Result<()> {
        self.rest = self.rest.trim_start();
        self.rest = self
            .rest
            .strip_prefix(token)
            .ok_or_else(|| Error::invalid(format!("XML mc-data: ожидается {token}")))?;
        Ok(())
    }
    fn text(&mut self, tag: &str) -> Result<String> {
        self.take(&format!("<{tag}>"))?;
        let end = self
            .rest
            .find('<')
            .ok_or_else(|| Error::invalid("незавершённый XML"))?;
        let raw = &self.rest[..end];
        if raw.contains("]]>") {
            return Err(Error::invalid("XML: необработанный ]]> запрещён"));
        }
        self.rest = &self.rest[end..];
        self.take(&format!("</{tag}>"))?;
        let mut result = String::new();
        let mut rest = raw;
        while let Some(index) = rest.find('&') {
            result.push_str(&rest[..index]);
            let tail = &rest[index..];
            let end = tail
                .find(';')
                .ok_or_else(|| Error::invalid("неверная XML-сущность"))?;
            let entity = &tail[..=end];
            result.push(match entity {
                "&amp;" => '&',
                "&lt;" => '<',
                "&gt;" => '>',
                "&quot;" => '"',
                "&apos;" => '\'',
                "&#13;" => '\r',
                _ => return Err(Error::invalid("неподдерживаемая XML-сущность")),
            });
            rest = &tail[end + 1..];
        }
        result.push_str(rest);
        xml_escape(&result)?;
        Ok(result)
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        self.nodes += 1;
        if depth > MAX_DEPTH || self.nodes > MAX_NODES {
            return Err(Error::Limit("глубина/число элементов XML".into()));
        }
        self.rest = self.rest.trim_start();
        if self.rest.starts_with("<null/>") {
            self.take("<null/>")?;
            return Ok(Value::Null);
        }
        if self.rest.starts_with("<string>") {
            return Ok(Value::String(self.text("string")?));
        }
        if self.rest.starts_with("<number>") {
            let n = self.text("number")?;
            let Value::Number(number) = parse_json(&n)? else {
                return Err(Error::invalid("XML number должен быть числом JSON"));
            };
            return Ok(Value::Number(number));
        }
        if self.rest.starts_with("<boolean>") {
            return match self.text("boolean")?.as_str() {
                "true" => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                _ => Err(Error::invalid("неверный boolean XML")),
            };
        }
        if self.rest.starts_with("<array>") {
            self.take("<array>")?;
            let mut values = Vec::new();
            while !self.rest.trim_start().starts_with("</array>") {
                values.push(self.value(depth + 1)?);
            }
            self.take("</array>")?;
            return Ok(Value::Array(values));
        }
        self.take("<object>")?;
        let mut members = Vec::new();
        let mut keys = BTreeSet::new();
        while !self.rest.trim_start().starts_with("</object>") {
            self.take("<member>")?;
            let key = self.text("key")?;
            if !keys.insert(key.clone()) {
                return Err(Error::invalid("повторяющийся ключ XML"));
            }
            let value = self.value(depth + 1)?;
            self.take("</member>")?;
            members.push((key, value));
        }
        self.take("</object>")?;
        Ok(Value::Object(members))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_preserves_numbers_unicode_and_types() {
        let input = r#"{"s":"\uD83D\uDE80\nПривет","n":123456789012345678901234567890,"b":true,"v":[null,-1.20e+04]}"#;
        let value = parse_json(input).unwrap();
        let xml = convert(input, "JSON", "XML").unwrap();
        assert_eq!(parse_xml(&xml).unwrap(), value);
        let json = convert(&xml, "XML", "JSON").unwrap();
        assert!(json.contains("123456789012345678901234567890"));
        assert!(json.contains('🚀'));
    }
    #[test]
    fn json_rejects_invalid_and_ambiguous_inputs() {
        for invalid in [
            "",
            "01",
            "[1,]",
            "{\"a\":1,\"a\":2}",
            "NaN",
            "1e",
            r#""\uD800""#,
            "{}x",
            "\"a\nb\"",
        ] {
            assert!(parse_json(invalid).is_err(), "accepted {invalid}");
        }
        assert!(parse_json(&format!("{}0{}", "[".repeat(70), "]".repeat(70))).is_err());
    }
    #[test]
    fn csv_matches_rfc_quoting_and_preserves_strings() {
        let csv = "name,note,zero\r\nИван,\"a,\"\"b\"\"\nnext\",001\r\n";
        let json = convert(csv, "CSV", "JSON").unwrap();
        assert_eq!(
            json,
            "[{\"name\":\"Иван\",\"note\":\"a,\\\"b\\\"\\nnext\",\"zero\":\"001\"}]\n"
        );
        assert_eq!(convert(&json, "JSON", "CSV").unwrap(), csv);
        let tsv = convert(csv, "CSV", "TSV").unwrap();
        assert!(tsv.starts_with("name\tnote\tzero\r\n"));
        assert_eq!(convert(&tsv, "TSV", "CSV").unwrap(), csv);
    }
    #[test]
    fn tables_reject_lossy_mappings_and_bad_rows() {
        for bad in [
            "",
            "a,a\n1,2",
            "a,b\n1",
            "a\n\"x",
            "a\nx\"",
            "a\n\"x\"junk",
            "a\n",
        ] {
            assert!(convert(bad, "CSV", "JSON").is_err(), "accepted {bad}");
        }
        for json in [
            "[]",
            "{}",
            "[{\"a\":null}]",
            "[{\"a\":1}]",
            "[{\"a\":\"x\"},{\"b\":\"y\"}]",
        ] {
            assert!(convert(json, "JSON", "CSV").is_err());
        }
    }
    #[test]
    fn xml_preserves_whitespace_and_rejects_external_entities() {
        let json = "{\" a \":\"  x\\ry\\n \",\"empty\":\"\"}";
        let xml = convert(json, "JSON", "XML").unwrap();
        assert_eq!(parse_xml(&xml).unwrap(), parse_json(json).unwrap());
        assert!(parse_xml("<!DOCTYPE x SYSTEM 'https://example.org'><x/>").is_err());
        assert!(parse_xml("<ordinary>XML</ordinary>").is_err());
    }
    #[test]
    fn jsonl_and_ini_have_defined_semantics() {
        assert_eq!(
            convert("[1,\"x\",null]", "JSON", "JSONL").unwrap(),
            "1\n\"x\"\nnull\n"
        );
        assert_eq!(
            convert("1\n\"x\"\nnull\n", "JSONL", "JSON").unwrap(),
            "[1,\"x\",null]\n"
        );
        assert!(convert("1\n\n2", "JSONL", "JSON").is_err());
        assert_eq!(
            convert("root = 001\n[sec]\nkey = true\n", "INI", "JSON").unwrap(),
            "{\"root\":\"001\",\"sec\":{\"key\":\"true\"}}\n"
        );
        assert!(convert("a=1\na=2", "INI", "JSON").is_err());
    }
}
