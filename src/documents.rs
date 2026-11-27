//! Portable LibreOffice is controlled over a private pipe with explicit safe load properties.

use crate::{
    convert,
    error::{Error, Result},
    external,
};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

fn office_source(source: &str) -> bool {
    matches!(
        source,
        "DOC"
            | "DOCX"
            | "ODT"
            | "RTF"
            | "TXT"
            | "XLS"
            | "XLSX"
            | "XLSM"
            | "ODS"
            | "CSV"
            | "TSV"
            | "PPT"
            | "PPTX"
            | "ODP"
            | "PPS"
            | "PPSX"
            | "PNG"
            | "JPG"
            | "TIFF"
            | "WEBP"
    )
}
fn pandoc_source(source: &str) -> bool {
    matches!(source, "MD" | "HTML" | "TEX" | "DOCX" | "ODT" | "RTF")
}
fn pandoc_target(target: &str) -> bool {
    matches!(
        target,
        "MD" | "HTML" | "TXT" | "DOCX" | "ODT" | "RTF" | "EPUB"
    )
}
pub(crate) fn supports(source: &str, target: &str) -> bool {
    if matches!(source, "XLS" | "XLSX" | "XLSM" | "ODS" | "CSV" | "TSV") {
        return matches!(target, "XLS" | "XLSX" | "ODS" | "PDF" | "HTML");
    }
    if matches!(source, "PPT" | "PPTX" | "ODP" | "PPS" | "PPSX") {
        return matches!(target, "PPT" | "PPTX" | "ODP" | "PDF");
    }
    if matches!(source, "PNG" | "JPG" | "TIFF" | "WEBP") {
        return target == "PDF";
    }
    (office_source(source)
        && matches!(
            target,
            "DOC" | "DOCX" | "ODT" | "RTF" | "TXT" | "HTML" | "PDF"
        ))
        || (pandoc_source(source) && pandoc_target(target))
        || (matches!(source, "MD" | "HTML" | "TEX") && target == "PDF")
        || (source == "TXT" && target == "EPUB")
}
pub(crate) fn available(source: &str, target: &str) -> bool {
    let office = external::tool("libreoffice/program/soffice.com").is_some()
        && external::tool("libreoffice/program/python.exe").is_some();
    let pandoc = external::tool("pandoc/pandoc.exe").is_some();
    if matches!(source, "MD" | "HTML" | "TEX") {
        return pandoc && (target != "PDF" || office);
    }
    if matches!(target, "MD" | "EPUB" | "HTML")
        && !matches!(source, "XLS" | "XLSX" | "XLSM" | "ODS" | "CSV" | "TSV")
    {
        return pandoc && (!matches!(source, "TXT" | "DOC") || office);
    }
    office
}
fn filter(source: &str, target: &str) -> Result<&'static str> {
    let sheet = matches!(source, "XLS" | "XLSX" | "XLSM" | "ODS" | "CSV" | "TSV");
    let slides = matches!(source, "PPT" | "PPTX" | "PPS" | "PPSX" | "ODP");
    let draw = matches!(source, "PNG" | "JPG" | "TIFF" | "WEBP");
    match target {
        "PDF" => Ok(if sheet {
            "calc_pdf_Export"
        } else if slides {
            "impress_pdf_Export"
        } else if draw {
            "draw_pdf_Export"
        } else {
            "writer_pdf_Export"
        }),
        "DOC" => Ok("MS Word 97"),
        "DOCX" => Ok("Office Open XML Text"),
        "ODT" => Ok("writer8"),
        "RTF" => Ok("Rich Text Format"),
        "TXT" => Ok("Text (encoded)"),
        "HTML" => Ok(if sheet {
            "HTML (StarCalc)"
        } else {
            "HTML (StarWriter)"
        }),
        "XLS" => Ok("MS Excel 97"),
        "XLSX" => Ok("Calc MS Excel 2007 XML"),
        "ODS" => Ok("calc8"),
        "PPT" => Ok("MS PowerPoint 97"),
        "PPTX" => Ok("Impress MS PowerPoint 2007 XML"),
        "ODP" => Ok("impress8"),
        _ => Err(Error::Unsupported(target.into())),
    }
}
fn pandoc(input: &Path, source: &str, output: &Path, target: &str) -> Result<()> {
    let executable = external::required("pandoc/pandoc.exe")?;
    let reader = match source {
        "MD" => "markdown-raw_html-raw_tex",
        "TEX" => "latex",
        "HTML" => "html",
        "DOCX" => "docx",
        "ODT" => "odt",
        "RTF" => "rtf",
        _ => return Err(Error::Unsupported(source.into())),
    };
    let writer = match target {
        "MD" => "commonmark",
        "HTML" => "html5",
        "TXT" => "plain",
        "DOCX" => "docx",
        "ODT" => "odt",
        "RTF" => "rtf",
        "EPUB" => "epub3",
        _ => return Err(Error::Unsupported(target.into())),
    };
    let mut args = external::args(&[
        "--sandbox",
        "--standalone",
        "--from",
        reader,
        "--to",
        writer,
        "--output",
    ]);
    args.push(external::native_path(output).into_os_string());
    args.push(external::native_path(input).into_os_string());
    if target == "HTML" {
        args.push("--embed-resources".into());
    }
    external::capture(
        &executable,
        &args,
        output
            .parent()
            .ok_or_else(|| Error::invalid("нет рабочей папки"))?,
        "Pandoc",
        Duration::from_secs(300),
    )?;
    Ok(())
}

fn uri(path: &Path) -> Result<String> {
    let native = external::native_path(path);
    let path = native
        .to_str()
        .ok_or_else(|| Error::invalid("LibreOffice: нужен Unicode-путь"))?
        .replace('\\', "/");
    let mut uri = String::from("file:///");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b':' | b'-' | b'_' | b'.' | b'~') {
            uri.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    Ok(uri)
}
struct OfficeProcess(std::process::Child);
impl Drop for OfficeProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn office(input: &Path, source: &str, output: &Path, target: &str) -> Result<()> {
    let executable = external::required("libreoffice/program/soffice.com")?;
    let python = external::required("libreoffice/program/python.exe")?;
    let work = output
        .parent()
        .ok_or_else(|| Error::invalid("нет рабочей папки"))?;
    let profile = work.join("office-profile");
    fs::create_dir(&profile).map_err(|e| Error::io("не удалось создать профиль", &profile, e))?;
    let configuration = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry">
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="MacroSecurityLevel" oor:op="fuse"><value>3</value></prop><prop oor:name="DisableMacrosExecution" oor:op="fuse"><value>true</value></prop></item>
<item oor:path="/org.openoffice.Office.Common/Misc"><prop oor:name="UseOpenCL" oor:op="fuse"><value>false</value></prop></item>
<item oor:path="/org.openoffice.Office.Common/VCL"><prop oor:name="UseSkia" oor:op="fuse"><value>false</value></prop><prop oor:name="DisableOpenGL" oor:op="fuse"><value>true</value></prop></item>
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="OOXMLRecalcMode" oor:op="fuse"><value>1</value></prop><prop oor:name="ODFRecalcMode" oor:op="fuse"><value>1</value></prop></item>
</oor:items>"#;
    let user = profile.join("user");
    fs::create_dir(&user).map_err(|e| Error::io("профиль LibreOffice", &user, e))?;
    fs::write(user.join("registrymodifications.xcu"), configuration)
        .map_err(|e| Error::io("профиль LibreOffice", &user, e))?;
    let helper = work.join("office-bridge.py");
    fs::write(&helper, include_str!("../scripts/office_convert.py"))
        .map_err(|e| Error::io("не удалось создать UNO bridge", &helper, e))?;
    let pipe = format!("mediaconvertor_{}", std::process::id());
    let mut command = Command::new(external::native_path(&executable));
    command
        .args([
            "--headless",
            "--nologo",
            "--nodefault",
            "--norestore",
            "--nolockcheck",
            "--nofirststartwizard",
        ])
        .arg(format!("-env:UserInstallation={}", uri(&profile)?))
        .arg(format!(
            "--accept=pipe,name={pipe};urp;StarOffice.ComponentContext"
        ))
        .env("SAL_DISABLE_OPENCL", "1")
        .env("SAL_DISABLEGL", "1")
        .env("SAL_DISABLESKIA", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir(work);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let _office = OfficeProcess(
        command
            .spawn()
            .map_err(|e| Error::io("не удалось запустить LibreOffice", &executable, e))?,
    );
    let mut args = external::args(&["-X", "utf8"]);
    args.push(external::native_path(&helper).into_os_string());
    args.push(pipe.into());
    args.push(external::native_path(input).into_os_string());
    args.push(external::native_path(output).into_os_string());
    args.push(filter(source, target)?.into());
    external::capture(
        &python,
        &args,
        work,
        "LibreOffice",
        Duration::from_secs(300),
    )?;
    if !output.is_file() {
        return Err(Error::invalid("LibreOffice не создал результат"));
    }
    Ok(())
}

fn text_document(input: &Path, work: &Path) -> Result<PathBuf> {
    let bytes = convert::read_limited(input, convert::MAX_TEXT_BYTES)?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| Error::invalid("TXT: нужен UTF-8"))?
        .trim_start_matches('\u{feff}');
    if text
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n' | '\t'))
    {
        return Err(Error::invalid("TXT содержит бинарные управляющие символы"));
    }
    let mut body = String::new();
    for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        body.push_str("<text:p>");
        for character in line.chars() {
            match character {
                ' ' => body.push_str("<text:s/>"),
                '\t' => body.push_str("<text:tab/>"),
                _ => body.push_str(&crate::text::escape_html(&character.to_string())),
            }
        }
        body.push_str("</text:p>");
    }
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:mimetype="application/vnd.oasis.opendocument.text" office:version="1.2"><office:body><office:text>{body}</office:text></office:body></office:document>"#
    );
    let path = work.join("literal.fodt");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| Error::io("не удалось создать текст документа", &path, e))?;
    file.write_all(document.as_bytes())
        .map_err(|e| Error::io("не удалось создать текст документа", &path, e))?;
    Ok(path)
}

pub(crate) fn convert(input: &Path, source: &str, output: &Path, target: &str) -> Result<()> {
    let work = output
        .parent()
        .ok_or_else(|| Error::invalid("нет рабочей папки"))?;
    if matches!(source, "MD" | "HTML" | "TEX") {
        if target == "PDF" {
            let intermediate = work.join("prepared.docx");
            pandoc(input, source, &intermediate, "DOCX")?;
            return office(&intermediate, "DOCX", output, target);
        }
        return pandoc(input, source, output, target);
    }
    if matches!(target, "MD" | "EPUB" | "HTML") && pandoc_source(source) {
        return pandoc(input, source, output, target);
    }
    let mut prepared = input.to_path_buf();
    let mut prepared_source = source;
    if source == "TXT" {
        prepared = text_document(input, work)?;
    } else if matches!(source, "CSV" | "TSV") {
        prepared = work.join("prepared.xlsx");
        crate::sheets::write_xlsx(&crate::sheets::read_rows(input, source)?, &prepared)?;
        prepared_source = "XLSX";
    } else if matches!(source, "PNG" | "JPG" | "TIFF" | "WEBP") {
        prepared = work.join("prepared.png");
        #[cfg(windows)]
        if source != "WEBP" {
            crate::windows::convert_image(input, source, &prepared, "PNG", &Default::default())?;
        } else {
            crate::image_backend::convert(input, source, &prepared, "PNG", &Default::default())?;
        }
        #[cfg(not(windows))]
        crate::image_backend::convert(input, source, &prepared, "PNG", &Default::default())?;
        prepared_source = "PNG";
    }
    if source == "TXT" && target == "EPUB" {
        let intermediate = work.join("prepared.docx");
        office(&prepared, source, &intermediate, "DOCX")?;
        return pandoc(&intermediate, "DOCX", output, "EPUB");
    }
    if source == "DOC" && target == "HTML" {
        let intermediate = work.join("prepared.docx");
        office(&prepared, source, &intermediate, "DOCX")?;
        return pandoc(&intermediate, "DOCX", output, "HTML");
    }
    office(&prepared, prepared_source, output, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_are_specific_to_document_category() {
        assert_eq!(filter("XLSX", "PDF").unwrap(), "calc_pdf_Export");
        assert_eq!(filter("PPTX", "PDF").unwrap(), "impress_pdf_Export");
        assert_eq!(filter("DOCX", "PDF").unwrap(), "writer_pdf_Export");
        assert!(!supports("PDF", "DOCX"));
    }
}
