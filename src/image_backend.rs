//! Additional raster codecs supplied by the image crate.

use crate::{
    convert::{self, Options},
    error::{Error, Result},
};
use image::{AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::{
    fs::OpenOptions,
    io::{BufWriter, Cursor, Write},
    path::Path,
};

fn format(name: &str) -> Option<ImageFormat> {
    match name {
        "PNG" => Some(ImageFormat::Png),
        "JPG" => Some(ImageFormat::Jpeg),
        "WEBP" => Some(ImageFormat::WebP),
        "GIF" => Some(ImageFormat::Gif),
        "BMP" => Some(ImageFormat::Bmp),
        "ICO" => Some(ImageFormat::Ico),
        "TIFF" => Some(ImageFormat::Tiff),
        "TGA" => Some(ImageFormat::Tga),
        "PPM" => Some(ImageFormat::Pnm),
        "DDS" => Some(ImageFormat::Dds),
        _ => None,
    }
}
pub(crate) fn supports(source: &str, target: &str) -> bool {
    format(source).is_some()
        && matches!(
            target,
            "PNG" | "JPG" | "WEBP" | "GIF" | "BMP" | "ICO" | "TIFF" | "TGA"
        )
}
fn image_error(error: image::ImageError) -> Error {
    Error::invalid(format!("изображение: {error}"))
}
fn check_size(width: u32, height: u32) -> Result<()> {
    if width == 0
        || height == 0
        || width > 32768
        || height > 32768
        || u64::from(width) * u64::from(height) > convert::MAX_PIXELS
    {
        return Err(Error::Limit(
            "изображение: до 32 млн пикселей и 32768 по стороне".into(),
        ));
    }
    Ok(())
}
pub(crate) fn convert(
    input: &Path,
    source: &str,
    output: &Path,
    target: &str,
    options: &Options,
) -> Result<()> {
    let bytes = convert::read_limited(input, convert::MAX_INPUT_BYTES)?;
    let source_format = format(source).ok_or_else(|| Error::Unsupported(source.into()))?;
    if !matches!(source, "TGA")
        && image::guess_format(&bytes).map_err(image_error)? != source_format
    {
        return Err(Error::invalid(
            "сигнатура изображения не совпадает с расширением",
        ));
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(32768);
    limits.max_alloc = Some(256 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(&bytes), source_format);
    reader.limits(limits.clone());
    let decoder = reader.into_decoder().map_err(image_error)?;
    let (width, height) = decoder.dimensions();
    check_size(width, height)?;
    let mut image = if source == "WEBP" {
        let mut decoder =
            image::codecs::webp::WebPDecoder::new(Cursor::new(&bytes)).map_err(image_error)?;
        decoder.set_limits(limits).map_err(image_error)?;
        if decoder.has_animation() {
            if options.frame > 5000 {
                return Err(Error::Limit("WEBP: кадр до 5000".into()));
            }
            let frame = decoder
                .into_frames()
                .nth((options.frame - 1) as usize)
                .ok_or_else(|| Error::invalid("кадр WEBP не существует"))?
                .map_err(image_error)?;
            DynamicImage::ImageRgba8(frame.into_buffer())
        } else {
            if options.frame != 1 {
                return Err(Error::invalid("изображение содержит один кадр"));
            }
            DynamicImage::from_decoder(decoder).map_err(image_error)?
        }
    } else {
        if options.frame != 1 {
            return Err(Error::invalid(
                "для этого дополнительного декодера доступен только кадр 1",
            ));
        }
        DynamicImage::from_decoder(decoder).map_err(image_error)?
    };
    check_size(image.width(), image.height())?;
    if target == "ICO" && (image.width() > 256 || image.height() > 256) {
        return Err(Error::invalid("ICO: максимум 256×256"));
    }
    if matches!(target, "JPG" | "BMP" | "GIF") {
        let mut rgba = image.to_rgba8();
        for pixel in rgba.pixels_mut() {
            let alpha = u32::from(pixel[3]);
            for (channel, bg) in pixel.0[..3].iter_mut().zip(options.background) {
                *channel = ((u32::from(*channel) * alpha + u32::from(bg) * (255 - alpha) + 127)
                    / 255) as u8;
            }
            pixel[3] = 255;
        }
        image = DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(rgba).to_rgb8());
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| Error::io("не удалось создать изображение", output, e))?;
    let mut writer = BufWriter::new(file);
    if target == "JPG" {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, options.quality)
            .encode_image(&image)
            .map_err(image_error)?;
    } else {
        image
            .write_to(
                &mut writer,
                format(target).ok_or_else(|| Error::Unsupported(target.into()))?,
            )
            .map_err(image_error)?;
    }
    writer
        .flush()
        .and_then(|()| writer.get_ref().sync_all())
        .map_err(|e| Error::io("не удалось записать изображение", output, e))
}
