//! Explicit FFmpeg profiles distinguish containers, codecs and stream selection.

use crate::{
    catalog::FormatId,
    convert::{self, Options},
    error::{Error, Result},
    external,
};
use serde_json::Value;
use std::{ffi::OsString, path::Path, time::Duration};

const AUDIO: &[&str] = &[
    "MP3", "WAV", "FLAC", "OGG", "AAC", "M4A", "OPUS", "WMA", "AIFF", "ALAC",
];
const VIDEO: &[&str] = &[
    "MP4", "MKV", "AVI", "MOV", "WEBM", "WMV", "FLV", "MPEG", "TS",
];

pub(crate) fn supports(source: &FormatId, target: &FormatId) -> bool {
    if source.category == "audio" && source.name != "MIDI" {
        return AUDIO.contains(&target.name.as_str());
    }
    if source.category == "video" {
        return AUDIO.contains(&target.name.as_str())
            || VIDEO.contains(&target.name.as_str())
            || matches!(target.name.as_str(), "PNG" | "JPG" | "GIF");
    }
    if matches!(source.name.as_str(), "GIF" | "APNG")
        && matches!(target.name.as_str(), "MP4" | "WEBM" | "AVI" | "APNG")
    {
        return true;
    }
    if matches!(source.name.as_str(), "AVIF" | "JXL" | "APNG")
        && matches!(
            target.name.as_str(),
            "PNG" | "JPG" | "WEBP" | "BMP" | "TIFF" | "GIF" | "AVIF"
        )
    {
        return true;
    }
    source.category == "image"
        && target.name == "AVIF"
        && matches!(
            source.name.as_str(),
            "PNG" | "JPG" | "WEBP" | "TIFF" | "JXL"
        )
}

fn accepted_container(source: &str, actual: &str) -> bool {
    let allowed: &[&str] = match source {
        "MP4" | "MOV" | "M4V" | "3GP" | "M4A" | "ALAC" | "AVIF" | "F4V" => {
            &["mov", "mp4", "m4a", "3gp", "3g2", "mj2"]
        }
        "MKV" | "MKA" | "WEBM" => &["matroska", "webm"],
        "AVI" => &["avi"],
        "WMV" | "WMA" | "ASF" => &["asf"],
        "FLV" => &["flv"],
        "MPEG" | "VOB" => &["mpeg", "mpegvideo"],
        "TS" | "MTS" => &["mpegts"],
        "RM" => &["rm"],
        "OGV" | "OGG" | "OPUS" => &["ogg"],
        "MP3" => &["mp3"],
        "WAV" => &["wav"],
        "AIFF" => &["aiff"],
        "FLAC" => &["flac"],
        "AAC" => &["aac"],
        "AMR" => &["amr"],
        "AC3" => &["ac3"],
        "DTS" => &["dts"],
        "APE" => &["ape"],
        "PNG" => &["png_pipe", "image2"],
        "JPG" => &["jpeg_pipe", "mjpeg", "image2"],
        "WEBP" => &["webp_pipe", "webp", "image2"],
        "TIFF" => &["tiff_pipe", "image2"],
        "JXL" => &["jpegxl_pipe", "image2"],
        "GIF" => &["gif"],
        "APNG" => &["apng"],
        _ => &[],
    };
    actual.split(',').any(|format| allowed.contains(&format))
}

fn probe(input: &Path, source: &str, work: &Path) -> Result<Value> {
    let executable = external::required("ffmpeg/ffprobe.exe")?;
    let mut args = external::args(&[
        "-v",
        "error",
        "-protocol_whitelist",
        "file,pipe",
        "-show_entries",
        "format=format_name,duration:stream=index,codec_type,codec_name,width,height:stream_disposition=attached_pic",
        "-of",
        "json",
    ]);
    args.push(external::native_path(input).into_os_string());
    let bytes = external::capture(&executable, &args, work, "FFprobe", Duration::from_secs(30))?;
    let metadata: Value = serde_json::from_slice(&bytes)
        .map_err(|e| Error::invalid(format!("ответ FFprobe: {e}")))?;
    let actual = metadata["format"]["format_name"]
        .as_str()
        .ok_or_else(|| Error::invalid("FFprobe не распознал контейнер"))?;
    if !accepted_container(source, actual) {
        return Err(Error::invalid(format!(
            "сигнатура {actual} не соответствует .{source}"
        )));
    }
    Ok(metadata)
}

fn audio_profile(target: &str, args: &mut Vec<OsString>) -> Result<()> {
    let profile: &[&str] = match target {
        "MP3" => &["-c:a", "libmp3lame", "-b:a", "192k", "-f", "mp3"],
        "WAV" => &["-c:a", "pcm_s16le", "-f", "wav"],
        "AIFF" => &["-c:a", "pcm_s16be", "-f", "aiff"],
        "FLAC" => &["-c:a", "flac", "-f", "flac"],
        "OGG" => &["-c:a", "libvorbis", "-q:a", "4", "-f", "ogg"],
        "AAC" => &["-c:a", "aac", "-b:a", "192k", "-f", "adts"],
        "M4A" => &["-c:a", "aac", "-b:a", "192k", "-f", "ipod"],
        "ALAC" => &["-c:a", "alac", "-f", "ipod"],
        "OPUS" => &["-c:a", "libopus", "-b:a", "128k", "-f", "opus"],
        "WMA" => &["-c:a", "wmav2", "-b:a", "192k", "-f", "asf"],
        _ => return Err(Error::Unsupported(target.into())),
    };
    args.extend(external::args(profile));
    Ok(())
}
fn video_profile(target: &str, args: &mut Vec<OsString>) -> Result<()> {
    let profile: &[&str] = match target {
        "MP4" => &[
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "23",
            "-c:a",
            "aac",
            "-movflags",
            "+faststart",
            "-f",
            "mp4",
        ],
        "MKV" => &[
            "-c:v", "libx264", "-preset", "fast", "-crf", "23", "-c:a", "aac", "-f", "matroska",
        ],
        "MOV" => &[
            "-c:v", "libx264", "-preset", "fast", "-crf", "23", "-c:a", "aac", "-f", "mov",
        ],
        "WEBM" => &[
            "-c:v",
            "libvpx-vp9",
            "-deadline",
            "good",
            "-cpu-used",
            "4",
            "-crf",
            "32",
            "-b:v",
            "0",
            "-c:a",
            "libopus",
            "-f",
            "webm",
        ],
        "AVI" => &[
            "-c:v",
            "mpeg4",
            "-q:v",
            "4",
            "-c:a",
            "libmp3lame",
            "-f",
            "avi",
        ],
        "WMV" => &[
            "-c:v", "wmv2", "-b:v", "2000k", "-c:a", "wmav2", "-f", "asf",
        ],
        "FLV" => &[
            "-c:v", "libx264", "-preset", "fast", "-crf", "23", "-c:a", "aac", "-f", "flv",
        ],
        "MPEG" => &[
            "-c:v",
            "mpeg2video",
            "-q:v",
            "4",
            "-c:a",
            "mp2",
            "-ar",
            "44100",
            "-f",
            "mpeg",
        ],
        "TS" => &[
            "-c:v", "libx264", "-preset", "fast", "-crf", "23", "-c:a", "aac", "-f", "mpegts",
        ],
        _ => return Err(Error::Unsupported(target.into())),
    };
    args.extend(external::args(profile));
    Ok(())
}

pub(crate) fn convert(
    input: &Path,
    source: &FormatId,
    output: &Path,
    target: &FormatId,
    options: &Options,
) -> Result<()> {
    let work = output
        .parent()
        .ok_or_else(|| Error::invalid("нет рабочей папки"))?;
    let metadata = probe(input, &source.name, work)?;
    let streams = metadata["streams"]
        .as_array()
        .ok_or_else(|| Error::invalid("в файле нет потоков"))?;
    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == "audio");
    let video = streams.iter().find(|stream| {
        stream["codec_type"] == "video"
            && stream["disposition"]["attached_pic"].as_u64().unwrap_or(0) == 0
    });
    let target_audio = target.category == "audio";
    let selected = if target_audio { audio } else { video }.ok_or_else(|| {
        Error::invalid(if target_audio {
            "нет аудиодорожки"
        } else {
            "нет видеопотока/изображения"
        })
    })?;
    let index = selected["index"]
        .as_u64()
        .ok_or_else(|| Error::invalid("неверный индекс потока"))?;
    if let Some(video) = video {
        let width = video["width"].as_u64().unwrap_or(0);
        let height = video["height"].as_u64().unwrap_or(0);
        if width == 0
            || height == 0
            || width > 32768
            || height > 32768
            || width.saturating_mul(height) > 67_108_864
        {
            return Err(Error::Limit("размер видеокадра".into()));
        }
        if target.category == "image" && width * height > convert::MAX_PIXELS {
            return Err(Error::Limit("изображение больше 32 млн пикселей".into()));
        }
    }
    if source.category == "image" && options.frame != 1 {
        return Err(Error::invalid(
            "для этого внешнего декодера доступен первый кадр",
        ));
    }
    let ffmpeg = external::required("ffmpeg/ffmpeg.exe")?;
    let mut args = external::args(&[
        "-hide_banner",
        "-nostdin",
        "-loglevel",
        "error",
        "-y",
        "-protocol_whitelist",
        "file,pipe",
        "-threads",
        "2",
    ]);
    if source.name == "GIF" {
        args.extend(external::args(&["-ignore_loop", "1"]));
    }
    args.push("-i".into());
    args.push(external::native_path(input).into_os_string());
    args.extend(external::args(&["-map"]));
    args.push(format!("0:{index}").into());
    args.extend(external::args(&[
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-threads",
        "2",
        "-filter_threads",
        "2",
    ]));
    let image_pipeline =
        target.category == "image" && !matches!(target.name.as_str(), "GIF" | "APNG" | "AVIF");
    let actual_output = if image_pipeline {
        work.join("decoded-frame.png")
    } else {
        output.to_path_buf()
    };
    if target_audio {
        args.extend(external::args(&["-vn", "-sn", "-dn"]));
        audio_profile(&target.name, &mut args)?;
    } else if image_pipeline {
        args.extend(external::args(&[
            "-an",
            "-sn",
            "-dn",
            "-frames:v",
            "1",
            "-c:v",
            "png",
            "-f",
            "image2",
            "-update",
            "1",
        ]));
    } else if target.name == "AVIF" {
        args.extend(external::args(&[
            "-an",
            "-frames:v",
            "1",
            "-c:v",
            "libaom-av1",
            "-still-picture",
            "1",
            "-cpu-used",
            "6",
            "-crf",
            "30",
            "-f",
            "avif",
        ]));
    } else if target.name == "GIF" {
        args.extend(external::args(&[
            "-an",
            "-t",
            "10",
            "-vf",
            "fps=10,scale=min(640\\,iw):-1:flags=lanczos",
            "-f",
            "gif",
        ]));
    } else if target.name == "APNG" {
        args.extend(external::args(&[
            "-an", "-t", "10", "-c:v", "apng", "-plays", "0", "-f", "apng",
        ]));
    } else {
        if let Some(audio) = audio {
            let index = audio["index"]
                .as_u64()
                .ok_or_else(|| Error::invalid("неверный индекс аудио"))?;
            args.push("-map".into());
            args.push(format!("0:{index}").into());
        }
        args.extend(external::args(&[
            "-sn",
            "-dn",
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2,format=yuv420p",
        ]));
        video_profile(&target.name, &mut args)?;
    }
    args.push(external::native_path(&actual_output).into_os_string());
    external::capture(&ffmpeg, &args, work, "FFmpeg", Duration::from_secs(1800))?;
    if image_pipeline {
        crate::image_backend::convert(&actual_output, "PNG", output, &target.name, options)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn containers_and_profiles_are_explicit() {
        assert!(accepted_container("M4A", "mov,mp4,m4a,3gp,3g2,mj2"));
        assert!(!accepted_container("MP4", "png_pipe"));
        let mut args = Vec::new();
        audio_profile("ALAC", &mut args).unwrap();
        assert!(args.contains(&OsString::from("ipod")));
        assert!(audio_profile("MIDI", &mut args).is_err());
    }
}
