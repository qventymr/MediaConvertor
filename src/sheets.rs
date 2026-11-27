//! Spreadsheet values are read passively; CSV strings never become executable formulas.

use crate::{
    convert, data,
    error::{Error, Result},
};
use calamine::{Reader, open_workbook_auto};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

pub(crate) fn supports(source: &str, target: &str) -> bool {
    (matches!(source, "CSV" | "TSV") && target == "XLSX")
        || (matches!(source, "XLS" | "XLSX" | "XLSM" | "XLSB" | "ODS")
            && matches!(target, "CSV" | "TSV" | "JSON" | "XML" | "HTML"))
}
fn invalid(error: impl std::fmt::Display) -> Error {
    Error::invalid(format!("таблица: {error}"))
}
fn check_rows(rows: &[Vec<String>]) -> Result<()> {
    let cells: usize = rows.iter().map(Vec::len).sum();
    if rows.is_empty()
        || rows.len() > 1_048_576
        || rows.iter().any(|row| row.len() > 16_384)
        || cells > 1_000_000
    {
        return Err(Error::Limit(
            "таблица: до 1 млн ячеек, 16384 столбцов и 1048576 строк".into(),
        ));
    }
    Ok(())
}
fn preflight_zip(input: &Path) -> Result<()> {
    let file =
        fs::File::open(input).map_err(|e| Error::io("не удалось открыть таблицу", input, e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(invalid)?;
    if zip.len() > 10_000 {
        return Err(Error::Limit("слишком много частей таблицы".into()));
    }
    let mut size = 0u64;
    for index in 0..zip.len() {
        size = size
            .checked_add(zip.by_index(index).map_err(invalid)?.size())
            .ok_or_else(|| Error::Limit("размер таблицы".into()))?;
    }
    if size > convert::MAX_OUTPUT_BYTES {
        return Err(Error::Limit("распакованная таблица больше 256 МиБ".into()));
    }
    Ok(())
}
pub(crate) fn read_rows(input: &Path, source: &str) -> Result<Vec<Vec<String>>> {
    if matches!(source, "CSV" | "TSV") {
        let bytes = convert::read_limited(input, convert::MAX_TEXT_BYTES)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| invalid("ожидается UTF-8"))?
            .trim_start_matches('\u{feff}');
        let rows = data::parse_delimited(text, if source == "CSV" { ',' } else { '\t' })?;
        check_rows(&rows)?;
        return Ok(rows);
    }
    if source != "XLS" {
        preflight_zip(input)?;
    }
    let mut workbook = open_workbook_auto(input).map_err(invalid)?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(|| invalid("нет первого листа"))?
        .map_err(invalid)?;
    let (height, width) = range.get_size();
    if height == 0 || width == 0 || height.saturating_mul(width) > 1_000_000 {
        return Err(Error::Limit(
            "первый лист пуст или больше 1 млн ячеек".into(),
        ));
    }
    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect();
    check_rows(&rows)?;
    Ok(rows)
}

pub(crate) fn write_xlsx(rows: &[Vec<String>], output: &Path) -> Result<()> {
    check_rows(rows)?;
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();
    for (row, cells) in rows.iter().enumerate() {
        for (column, value) in cells.iter().enumerate() {
            sheet
                .write_string(row as u32, column as u16, value)
                .map_err(invalid)?;
        }
    }
    workbook.save(output).map_err(invalid)
}
pub(crate) fn convert(input: &Path, source: &str, output: &Path, target: &str) -> Result<()> {
    let rows = read_rows(input, source)?;
    if target == "XLSX" {
        return write_xlsx(&rows, output);
    }
    let mut csv = String::new();
    data::write_delimited(&rows, if target == "TSV" { '\t' } else { ',' }, &mut csv);
    let result = if matches!(target, "CSV" | "TSV") {
        csv
    } else {
        data::convert(&csv, "CSV", target)?
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| Error::io("не удалось создать таблицу", output, e))?;
    file.write_all(result.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| Error::io("не удалось записать таблицу", output, e))
}
