//! WIC vtables mirror the installed Windows SDK wincodec.h; only Microsoft codecs are used.

use super::system::wide;
use crate::{
    convert::{self, Options},
    error::{Error, Result},
};
use std::{
    ffi::c_void,
    fs::{self, OpenOptions},
    io::Write,
    marker::PhantomData,
    path::Path,
    ptr,
    rc::Rc,
};

type HResult = i32;
type Raw = *mut c_void;
type Out = *mut Raw;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Guid {
    a: u32,
    b: u16,
    c: u16,
    d: [u8; 8],
}
const fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid {
    Guid { a, b, c, d }
}
const FACTORY: Guid = guid(
    0xcacaf262,
    0x9370,
    0x4615,
    [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a],
);
const FACTORY_IID: Guid = guid(
    0xec5ec8a9,
    0xc395,
    0x4314,
    [0x9c, 0x77, 0x54, 0xd7, 0xa9, 0x35, 0xff, 0x70],
);
const MICROSOFT: Guid = guid(
    0xf0e749ca,
    0xedef,
    0x4589,
    [0xa7, 0x3a, 0xee, 0x0e, 0x62, 0x6a, 0x2a, 0x2b],
);
const PNG: Guid = guid(
    0x1b7cfaf4,
    0x713f,
    0x473c,
    [0xbb, 0xcd, 0x61, 0x37, 0x42, 0x5f, 0xae, 0xaf],
);
const JPEG: Guid = guid(
    0x19e4a5aa,
    0x5662,
    0x4fc5,
    [0xa0, 0xc0, 0x17, 0x58, 0x02, 0x8e, 0x10, 0x57],
);
const BMP: Guid = guid(
    0x0af1d87e,
    0xfcfe,
    0x4188,
    [0xbd, 0xeb, 0xa7, 0x90, 0x64, 0x71, 0xcb, 0xe3],
);
const GIF: Guid = guid(
    0x1f8a5601,
    0x7d4d,
    0x4cbd,
    [0x9c, 0x82, 0x1b, 0xc8, 0xd4, 0xee, 0xb9, 0xa5],
);
const TIFF: Guid = guid(
    0x163bcc30,
    0xe2e9,
    0x4f0b,
    [0x96, 0x1d, 0xa3, 0xe9, 0xfd, 0xb7, 0x88, 0xa3],
);
const ICO: Guid = guid(
    0xa3a860c4,
    0x338f,
    0x4c17,
    [0x91, 0x9a, 0xfb, 0xa4, 0xb5, 0x62, 0x8f, 0x21],
);
const fn pixel(last: u8) -> Guid {
    guid(
        0x6fddc324,
        0x4e03,
        0x4bfe,
        [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, last],
    )
}
const BGRA: Guid = pixel(15);
const BGR24: Guid = pixel(12);
const INDEXED8: Guid = pixel(4);

#[repr(C)]
struct Unknown {
    query: unsafe extern "system" fn(Raw, *const Guid, Out) -> HResult,
    add_ref: unsafe extern "system" fn(Raw) -> u32,
    release: unsafe extern "system" fn(Raw) -> u32,
}
#[repr(C)]
struct FactoryVt {
    base: Unknown,
    decoder: unsafe extern "system" fn(Raw, *const u16, *const Guid, u32, u32, Out) -> HResult,
    unused_4_7: [usize; 4],
    encoder: unsafe extern "system" fn(Raw, *const Guid, *const Guid, Out) -> HResult,
    palette: unsafe extern "system" fn(Raw, Out) -> HResult,
    converter: unsafe extern "system" fn(Raw, Out) -> HResult,
    unused_11_13: [usize; 3],
    stream: unsafe extern "system" fn(Raw, Out) -> HResult,
    unused_15_19: [usize; 5],
    bitmap_memory:
        unsafe extern "system" fn(Raw, u32, u32, *const Guid, u32, u32, *mut u8, Out) -> HResult,
}
#[repr(C)]
struct DecoderVt {
    base: Unknown,
    unused_3_4: [usize; 2],
    container: unsafe extern "system" fn(Raw, *mut Guid) -> HResult,
    info: usize,
    palette: unsafe extern "system" fn(Raw, Raw) -> HResult,
    metadata: unsafe extern "system" fn(Raw, Out) -> HResult,
    unused_9_11: [usize; 3],
    count: unsafe extern "system" fn(Raw, *mut u32) -> HResult,
    frame: unsafe extern "system" fn(Raw, u32, Out) -> HResult,
}
#[repr(C)]
struct SourceVt {
    base: Unknown,
    size: unsafe extern "system" fn(Raw, *mut u32, *mut u32) -> HResult,
    format: unsafe extern "system" fn(Raw, *mut Guid) -> HResult,
    resolution: unsafe extern "system" fn(Raw, *mut f64, *mut f64) -> HResult,
    palette: unsafe extern "system" fn(Raw, Raw) -> HResult,
    pixels: unsafe extern "system" fn(Raw, *const c_void, u32, u32, *mut u8) -> HResult,
}
#[repr(C)]
struct DecodeFrameVt {
    source: SourceVt,
    metadata: unsafe extern "system" fn(Raw, Out) -> HResult,
}
#[repr(C)]
struct MetadataVt {
    base: Unknown,
    unused_3_4: [usize; 2],
    query: unsafe extern "system" fn(Raw, *const u16, *mut Variant) -> HResult,
}
#[repr(C)]
struct PaletteVt {
    base: Unknown,
    unused_3_8: [usize; 6],
    colors: unsafe extern "system" fn(Raw, u32, *mut u32, *mut u32) -> HResult,
}
#[repr(C)]
struct ConverterVt {
    source: SourceVt,
    initialize: unsafe extern "system" fn(Raw, Raw, *const Guid, u32, Raw, f64, u32) -> HResult,
}
#[repr(C)]
struct StreamVt {
    base: Unknown,
    unused_3_14: [usize; 12],
    filename: unsafe extern "system" fn(Raw, *const u16, u32) -> HResult,
}
#[repr(C)]
struct EncoderVt {
    base: Unknown,
    initialize: unsafe extern "system" fn(Raw, Raw, u32) -> HResult,
    unused_4_9: [usize; 6],
    frame: unsafe extern "system" fn(Raw, Out, Out) -> HResult,
    commit: unsafe extern "system" fn(Raw) -> HResult,
}
#[repr(C)]
struct FrameVt {
    base: Unknown,
    initialize: unsafe extern "system" fn(Raw, Raw) -> HResult,
    size: unsafe extern "system" fn(Raw, u32, u32) -> HResult,
    resolution: unsafe extern "system" fn(Raw, f64, f64) -> HResult,
    format: unsafe extern "system" fn(Raw, *mut Guid) -> HResult,
    color_contexts: usize,
    palette: unsafe extern "system" fn(Raw, Raw) -> HResult,
    thumbnail: usize,
    write_pixels: usize,
    source: unsafe extern "system" fn(Raw, Raw, *const c_void) -> HResult,
    commit: unsafe extern "system" fn(Raw) -> HResult,
}
#[repr(C)]
struct PropertyVt {
    base: Unknown,
    read: usize,
    write: unsafe extern "system" fn(Raw, u32, *mut Property, *mut Variant) -> HResult,
}
#[repr(C)]
struct Property {
    kind: u32,
    vt: u16,
    clip: u16,
    hint: u32,
    name: *mut u16,
    clsid: Guid,
}
#[repr(C)]
struct Variant {
    vt: u16,
    reserved: [u16; 3],
    data: [usize; 2],
}

struct Com<T> {
    raw: Raw,
    marker: PhantomData<(T, Rc<()>)>,
}
impl<T> Com<T> {
    fn vt(&self) -> &T {
        // SAFETY: each constructor below adopts a non-null interface of exactly T; COM owns its vtable until Release.
        unsafe { &**(self.raw as *const *const T) }
    }
}
impl<T> Drop for Com<T> {
    fn drop(&mut self) {
        // SAFETY: every COM interface starts with IUnknown, and this wrapper owns one reference on its creating thread.
        unsafe {
            let base = &**(self.raw as *const *const Unknown);
            (base.release)(self.raw);
        }
    }
}
fn check(code: HResult, operation: &'static str) -> Result<()> {
    if code < 0 {
        Err(Error::System { operation, code })
    } else {
        Ok(())
    }
}
// This private helper is called only with SDK-verified methods returning the matching T.
fn output<T>(operation: &'static str, function: impl FnOnce(Out) -> HResult) -> Result<Com<T>> {
    let mut raw = ptr::null_mut();
    check(function(&mut raw), operation)?;
    if raw.is_null() {
        return Err(Error::invalid("Windows вернула пустой COM-интерфейс"));
    }
    Ok(Com {
        raw,
        marker: PhantomData,
    })
}

struct Apartment(PhantomData<Rc<()>>);
impl Apartment {
    fn new() -> Result<Self> {
        // SAFETY: the worker/test thread initializes its own MTA, balanced by Apartment::drop.
        check(unsafe { CoInitializeEx(ptr::null(), 0) }, "CoInitializeEx")?;
        Ok(Self(PhantomData))
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: only constructed after successful CoInitializeEx, on the same thread.
        unsafe {
            CoUninitialize();
        }
    }
}
fn factory() -> Result<Com<FactoryVt>> {
    output("создание Windows Imaging Component", |out| {
        // SAFETY: CLSID/IID are the WIC factory identifiers; out points to valid interface storage.
        unsafe { CoCreateInstance(&FACTORY, ptr::null_mut(), 1, &FACTORY_IID, out) }
    })
}

struct Image {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}
fn pixel_bytes(width: u32, height: u32) -> Result<usize> {
    let pixels = u64::from(width) * u64::from(height);
    if width == 0 || height == 0 || width > 32768 || height > 32768 || pixels > convert::MAX_PIXELS
    {
        return Err(Error::Limit(
            "изображение: до 32 млн пикселей, сторона до 32768".into(),
        ));
    }
    usize::try_from(pixels * 4).map_err(|_| Error::Limit("размер изображения".into()))
}
fn container(name: &str) -> Result<Guid> {
    match name {
        "PNG" => Ok(PNG),
        "JPG" => Ok(JPEG),
        "BMP" => Ok(BMP),
        "GIF" => Ok(GIF),
        "TIFF" => Ok(TIFF),
        "ICO" => Ok(ICO),
        _ => Err(Error::Unsupported(name.into())),
    }
}

fn reject_apng(path: &Path) -> Result<()> {
    let bytes = convert::read_limited(path, convert::MAX_INPUT_BYTES)?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(Error::invalid("неверная сигнатура PNG"));
    }
    let mut pos = 8usize;
    while pos < bytes.len() {
        let chunk = bytes
            .get(pos..pos + 8)
            .ok_or_else(|| Error::invalid("обрезанный PNG"))?;
        let size = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as usize;
        if &chunk[4..8] == b"acTL" {
            return Err(Error::Unavailable(
                "анимированный PNG требует полноценного APNG backend".into(),
            ));
        }
        pos = pos
            .checked_add(size)
            .and_then(|v| v.checked_add(12))
            .filter(|v| *v <= bytes.len())
            .ok_or_else(|| Error::invalid("неверная длина PNG chunk"))?;
        if &chunk[4..8] == b"IEND" {
            return Ok(());
        }
    }
    Err(Error::invalid("нет IEND PNG"))
}

fn decode(factory: &Com<FactoryVt>, path: &Path, name: &str, frame_index: u32) -> Result<Image> {
    if name == "TGA" {
        if frame_index != 1 {
            return Err(Error::invalid("TGA содержит один кадр"));
        }
        return read_tga(&convert::read_limited(path, convert::MAX_INPUT_BYTES)?);
    }
    if name == "PPM" {
        if frame_index != 1 {
            return Err(Error::invalid("PPM/PGM/PBM содержит один кадр"));
        }
        return read_pnm(&convert::read_limited(path, convert::MAX_INPUT_BYTES)?);
    }
    let metadata =
        fs::metadata(path).map_err(|e| Error::io("не удалось прочитать изображение", path, e))?;
    if metadata.len() > convert::MAX_INPUT_BYTES {
        return Err(Error::Limit("размер изображения больше 128 МиБ".into()));
    }
    if name == "PNG" {
        reject_apng(path)?;
    }
    let filename = wide(path.as_os_str());
    let decoder: Com<DecoderVt> =
        output("декодирование изображения", |out| {
            // SAFETY: the factory is live, path is NUL-terminated, and out is Decoder interface storage.
            unsafe {
                (factory.vt().decoder)(
                    factory.raw,
                    filename.as_ptr(),
                    &MICROSOFT,
                    0x8000_0000,
                    0,
                    out,
                )
            }
        })?;
    let mut actual = PNG;
    check(
        // SAFETY: decoder owns this interface and actual is writable GUID storage.
        unsafe { (decoder.vt().container)(decoder.raw, &mut actual) },
        "проверка контейнера изображения",
    )?;
    if actual != container(name)? {
        return Err(Error::invalid(
            "сигнатура изображения не совпадает с расширением",
        ));
    }
    let mut count = 0;
    check(
        // SAFETY: count is writable; the decoder is live.
        unsafe { (decoder.vt().count)(decoder.raw, &mut count) },
        "число кадров",
    )?;
    if frame_index == 0 || frame_index > count {
        return Err(Error::invalid(format!(
            "кадр/страница {frame_index} не существует; всего {count}"
        )));
    }
    if name == "GIF" {
        return decode_gif(factory, &decoder, frame_index);
    }
    let source: Com<SourceVt> = output("выбор кадра", |out| {
        // SAFETY: index is in the decoder's frame range; frame interface starts with IWICBitmapSource.
        unsafe { (decoder.vt().frame)(decoder.raw, frame_index - 1, out) }
    })?;
    let (mut width, mut height) = (0, 0);
    check(
        // SAFETY: both size outputs are live u32 variables.
        unsafe { (source.vt().size)(source.raw, &mut width, &mut height) },
        "размер изображения",
    )?;
    let len = pixel_bytes(width, height)?;
    let converter = format_converter(factory, source.raw, &BGRA)?;
    let mut pixels = vec![0; len];
    check(
        // SAFETY: BGRA uses width*4 bytes per row; the checked buffer contains exactly height rows.
        unsafe {
            (converter.vt().source.pixels)(
                converter.raw,
                ptr::null(),
                width * 4,
                len as u32,
                pixels.as_mut_ptr(),
            )
        },
        "чтение пикселей",
    )?;
    Ok(Image {
        width,
        height,
        pixels,
    })
}

fn metadata_number(reader: &Com<MetadataVt>, name: &str) -> Result<Option<u32>> {
    let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let mut value = Variant {
        vt: 0,
        reserved: [0; 3],
        data: [0; 2],
    };
    // SAFETY: the query string and PROPVARIANT output are initialized and live for the COM call.
    let code = unsafe { (reader.vt().query)(reader.raw, name.as_ptr(), &mut value) };
    let result = if matches!(code as u32, 0x88982f40 | 0x88982f41) {
        Ok(None)
    } else {
        check(code, "чтение метаданных GIF").and_then(|()| match value.vt {
            17 => Ok(Some((value.data[0] & 0xff) as u32)),
            18 => Ok(Some((value.data[0] & 0xffff) as u32)),
            19 => Ok(Some(value.data[0] as u32)),
            11 => Ok(Some(u32::from(value.data[0] & 0xffff != 0))),
            _ => Err(Error::invalid("GIF: неверный тип метаданных")),
        })
    };
    // SAFETY: the PROPVARIANT was zero-initialized and only populated by WIC; clearing releases any returned allocation.
    unsafe {
        PropVariantClear(&mut value);
    }
    result
}

fn decode_gif(factory: &Com<FactoryVt>, decoder: &Com<DecoderVt>, selected: u32) -> Result<Image> {
    if selected > 5000 {
        return Err(Error::Limit("GIF: выбор кадра до 5000".into()));
    }
    let metadata: Com<MetadataVt> = output("метаданные GIF", |out| {
        // SAFETY: decoder returns IWICMetadataQueryReader into matching interface storage.
        unsafe { (decoder.vt().metadata)(decoder.raw, out) }
    })?;
    let width = metadata_number(&metadata, "/logscrdesc/Width")?
        .ok_or_else(|| Error::invalid("GIF: нет ширины экрана"))?;
    let height = metadata_number(&metadata, "/logscrdesc/Height")?
        .ok_or_else(|| Error::invalid("GIF: нет высоты экрана"))?;
    let size = pixel_bytes(width, height)?;
    let mut background = [0u8; 4];
    if metadata_number(&metadata, "/logscrdesc/GlobalColorTableFlag")?.unwrap_or(0) != 0 {
        let index =
            metadata_number(&metadata, "/logscrdesc/BackgroundColorIndex")?.unwrap_or(0) as usize;
        let palette: Com<PaletteVt> = output("глобальная палитра GIF", |out| {
            // SAFETY: factory returns IWICPalette, whose GetColors is declared in PaletteVt.
            unsafe { (factory.vt().palette)(factory.raw, out) }
        })?;
        check(
            // SAFETY: decoder and palette are live in this apartment; CopyPalette initializes the palette.
            unsafe { (decoder.vt().palette)(decoder.raw, palette.raw) },
            "чтение палитры GIF",
        )?;
        let mut colors = [0u32; 256];
        let mut count = 0;
        check(
            // SAFETY: colors contains 256 writable WICColor entries, and count is writable u32 storage.
            unsafe { (palette.vt().colors)(palette.raw, 256, colors.as_mut_ptr(), &mut count) },
            "цвета палитры GIF",
        )?;
        if index >= count.min(256) as usize {
            return Err(Error::invalid("GIF: неверный индекс фона"));
        }
        let color = colors[index];
        background = [color as u8, (color >> 8) as u8, (color >> 16) as u8, 255];
    }
    let mut canvas = vec![0u8; size];
    for index in 0..selected {
        let frame: Com<DecodeFrameVt> = output("кадр GIF", |out| {
            // SAFETY: index is below the validated selected frame count; WIC returns IWICBitmapFrameDecode.
            unsafe { (decoder.vt().frame)(decoder.raw, index, out) }
        })?;
        let reader: Com<MetadataVt> = output("метаданные кадра GIF", |out| {
            // SAFETY: frame owns a valid IWICBitmapFrameDecode and returns its metadata query reader.
            unsafe { (frame.vt().metadata)(frame.raw, out) }
        })?;
        let left = metadata_number(&reader, "/imgdesc/Left")?.unwrap_or(0);
        let top = metadata_number(&reader, "/imgdesc/Top")?.unwrap_or(0);
        let disposal = metadata_number(&reader, "/grctlext/Disposal")?.unwrap_or(0);
        let transparent = metadata_number(&reader, "/grctlext/TransparencyFlag")?.unwrap_or(0) != 0;
        if disposal > 3 {
            return Err(Error::invalid(
                "GIF: неподдерживаемый способ удаления кадра",
            ));
        }
        if index == 0 {
            if transparent {
                background = [0; 4];
            }
            for pixel in canvas.as_chunks_mut::<4>().0 {
                pixel.copy_from_slice(&background);
            }
        }
        let (mut frame_width, mut frame_height) = (0, 0);
        check(
            // SAFETY: initialized u32 outputs receive this frame's size.
            unsafe { (frame.vt().source.size)(frame.raw, &mut frame_width, &mut frame_height) },
            "размер кадра GIF",
        )?;
        let frame_bytes = pixel_bytes(frame_width, frame_height)?;
        if u64::from(left) + u64::from(frame_width) > u64::from(width)
            || u64::from(top) + u64::from(frame_height) > u64::from(height)
        {
            return Err(Error::invalid("GIF: кадр выходит за пределы экрана"));
        }
        let saved = if disposal == 3 && index + 1 < selected {
            Some(canvas.clone())
        } else {
            None
        };
        let converter = format_converter(factory, frame.raw, &BGRA)?;
        let mut pixels = vec![0u8; frame_bytes];
        check(
            // SAFETY: dimensions and buffer are checked, with a tightly packed BGRA stride.
            unsafe {
                (converter.vt().source.pixels)(
                    converter.raw,
                    ptr::null(),
                    frame_width * 4,
                    frame_bytes as u32,
                    pixels.as_mut_ptr(),
                )
            },
            "пиксели кадра GIF",
        )?;
        for (offset, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            let x = offset % frame_width as usize + left as usize;
            let y = offset / frame_width as usize + top as usize;
            let destination = (y * width as usize + x) * 4;
            canvas[destination..destination + 4].copy_from_slice(pixel);
        }
        if index + 1 == selected {
            break;
        }
        match disposal {
            2 => {
                for y in top..top + frame_height {
                    for x in left..left + frame_width {
                        let offset = (y as usize * width as usize + x as usize) * 4;
                        canvas[offset..offset + 4].copy_from_slice(&background);
                    }
                }
            }
            3 => {
                if let Some(saved) = saved {
                    canvas = saved;
                }
            }
            _ => {}
        }
    }
    Ok(Image {
        width,
        height,
        pixels: canvas,
    })
}

fn format_converter(
    factory: &Com<FactoryVt>,
    source: Raw,
    format: &Guid,
) -> Result<Com<ConverterVt>> {
    let converter: Com<ConverterVt> = output(
        "создание конвертера пикселей",
        |out| {
            // SAFETY: factory returns IWICFormatConverter, which matches ConverterVt.
            unsafe { (factory.vt().converter)(factory.raw, out) }
        },
    )?;
    check(
        // SAFETY: all callers keep the source alive through use of the converter. The format GUID is a supported SDK constant.
        unsafe {
            (converter.vt().initialize)(
                converter.raw,
                source,
                format,
                0,
                ptr::null_mut(),
                0.0,
                if *format == INDEXED8 { 1 } else { 0 },
            )
        },
        "преобразование пикселей",
    )?;
    Ok(converter)
}

fn flatten(image: &mut Image, background: [u8; 3]) {
    let bg = [background[2], background[1], background[0]];
    for pixel in image.pixels.as_chunks_mut::<4>().0 {
        let alpha = u32::from(pixel[3]);
        for (channel, background) in pixel[..3].iter_mut().zip(bg) {
            *channel = ((u32::from(*channel) * alpha + u32::from(background) * (255 - alpha) + 127)
                / 255) as u8;
        }
        pixel[3] = 255;
    }
}

fn encode(
    factory: &Com<FactoryVt>,
    image: &mut Image,
    output_path: &Path,
    name: &str,
    quality: u8,
) -> Result<()> {
    let filename = wide(output_path.as_os_str());
    let stream: Com<StreamVt> = output(
        "создание потока изображения",
        |out| {
            // SAFETY: factory returns IWICStream, matching StreamVt.
            unsafe { (factory.vt().stream)(factory.raw, out) }
        },
    )?;
    check(
        // SAFETY: the scratch path is NUL-terminated and is used exclusively by this worker.
        unsafe { (stream.vt().filename)(stream.raw, filename.as_ptr(), 0x4000_0000) },
        "открытие результата изображения",
    )?;
    let format = container(name)?;
    let encoder: Com<EncoderVt> = output("создание энкодера", |out| {
        // SAFETY: container/vendor are valid GUIDs; factory returns IWICBitmapEncoder.
        unsafe { (factory.vt().encoder)(factory.raw, &format, &MICROSOFT, out) }
    })?;
    check(
        // SAFETY: the stream remains alive until after encoder commit; 2 is WICBitmapEncoderNoCache.
        unsafe { (encoder.vt().initialize)(encoder.raw, stream.raw, 2) },
        "инициализация энкодера",
    )?;
    let mut raw_options = ptr::null_mut();
    let frame: Com<FrameVt> = output("создание кадра результата", |out| {
        // SAFETY: output slots match IWICBitmapFrameEncode and IPropertyBag2.
        unsafe { (encoder.vt().frame)(encoder.raw, out, &mut raw_options) }
    })?;
    let options: Option<Com<PropertyVt>> = if raw_options.is_null() {
        None
    } else {
        Some(Com {
            raw: raw_options,
            marker: PhantomData,
        })
    };
    if name == "JPG" {
        if let Some(options) = &options {
            let mut name: Vec<u16> = "ImageQuality\0".encode_utf16().collect();
            let mut property = Property {
                kind: 0,
                vt: 4,
                clip: 0,
                hint: 0,
                name: name.as_mut_ptr(),
                clsid: guid(0, 0, 0, [0; 8]),
            };
            let mut value = Variant {
                vt: 4,
                reserved: [0; 3],
                data: [(f32::from(quality) / 100.0).to_bits() as usize, 0],
            };
            check(
                // SAFETY: one PROPBAG2 and one VT_R4 VARIANT have SDK-correct layout and live storage.
                unsafe { (options.vt().write)(options.raw, 1, &mut property, &mut value) },
                "качество JPEG",
            )?;
        } else {
            return Err(Error::Unavailable(
                "энкодер JPEG не предоставляет настройку качества".into(),
            ));
        }
    }
    check(
        // SAFETY: optional property bag belongs to this frame; it lives through initialization.
        unsafe {
            (frame.vt().initialize)(
                frame.raw,
                options.as_ref().map_or(ptr::null_mut(), |o| o.raw),
            )
        },
        "инициализация кадра",
    )?;
    check(
        // SAFETY: dimensions have passed pixel_bytes bounds checking.
        unsafe { (frame.vt().size)(frame.raw, image.width, image.height) },
        "размер результата",
    )?;
    check(
        // SAFETY: finite, positive DPI values require no additional storage.
        unsafe { (frame.vt().resolution)(frame.raw, 96.0, 96.0) },
        "DPI результата",
    )?;
    let requested = if name == "JPG" || name == "BMP" {
        BGR24
    } else if name == "GIF" {
        INDEXED8
    } else {
        BGRA
    };
    let mut accepted = requested;
    check(
        // SAFETY: the encoder may negotiate its pixel format through a writable GUID.
        unsafe { (frame.vt().format)(frame.raw, &mut accepted) },
        "формат пикселей результата",
    )?;
    if accepted != requested {
        return Err(Error::Unavailable(
            "системный энкодер не поддержал выбранный формат пикселей".into(),
        ));
    }
    let bitmap: Com<SourceVt> = output(
        "создание растрового источника",
        |out| {
            // SAFETY: pixel storage is live and exclusively borrowed until after WriteSource; dimensions/stride/size match BGRA.
            unsafe {
                (factory.vt().bitmap_memory)(
                    factory.raw,
                    image.width,
                    image.height,
                    &BGRA,
                    image.width * 4,
                    image.pixels.len() as u32,
                    image.pixels.as_mut_ptr(),
                    out,
                )
            }
        },
    )?;
    let converter = format_converter(factory, bitmap.raw, &accepted)?;
    let _palette = if name == "GIF" {
        let palette: Com<Unknown> = output("создание палитры GIF", |out| {
            // SAFETY: factory returns IWICPalette; Unknown suffices because only Release is used directly.
            unsafe { (factory.vt().palette)(factory.raw, out) }
        })?;
        check(
            // SAFETY: converter is indexed; CopyPalette initializes the live IWICPalette object.
            unsafe { (converter.vt().source.palette)(converter.raw, palette.raw) },
            "палитра GIF",
        )?;
        check(
            // SAFETY: the initialized palette belongs to the same COM apartment and remains live through commit.
            unsafe { (frame.vt().palette)(frame.raw, palette.raw) },
            "палитра результата GIF",
        )?;
        Some(palette)
    } else {
        None
    };
    check(
        // SAFETY: all sources, pixel buffers and palette are live; null rectangle writes the full image.
        unsafe { (frame.vt().source)(frame.raw, converter.raw, ptr::null()) },
        "запись изображения",
    )?;
    check(
        // SAFETY: frame has been fully initialized and written.
        unsafe { (frame.vt().commit)(frame.raw) },
        "завершение кадра",
    )?;
    check(
        // SAFETY: all frame commits succeeded and stream is still open.
        unsafe { (encoder.vt().commit)(encoder.raw) },
        "завершение изображения",
    )
}

pub(crate) fn convert_image(
    input: &Path,
    source: &str,
    output: &Path,
    target: &str,
    options: &Options,
) -> Result<()> {
    let _apartment = Apartment::new()?;
    let factory = factory()?;
    let mut image = decode(&factory, input, source, options.frame)?;
    if matches!(target, "JPG" | "BMP" | "GIF") {
        flatten(&mut image, options.background);
    }
    match target {
        "TGA" => write_tga(&image, output),
        "ICO" => {
            if image.width > 256 || image.height > 256 {
                return Err(Error::invalid(
                    "для ICO размер должен быть не больше 256×256; автоматическое уменьшение не выполняется",
                ));
            }
            let png_path = output.with_extension("icon-payload.png");
            encode(&factory, &mut image, &png_path, "PNG", options.quality)?;
            let png = convert::read_limited(&png_path, convert::MAX_OUTPUT_BYTES)?;
            let mut icon = Vec::with_capacity(22 + png.len());
            icon.extend_from_slice(&[
                0,
                0,
                1,
                0,
                1,
                0,
                image.width as u8,
                image.height as u8,
                0,
                0,
                1,
                0,
                32,
                0,
            ]);
            icon.extend_from_slice(&(png.len() as u32).to_le_bytes());
            icon.extend_from_slice(&22u32.to_le_bytes());
            icon.extend_from_slice(&png);
            write_new(output, &icon)?;
            fs::remove_file(&png_path)
                .map_err(|e| Error::io("не удалось удалить временный PNG", &png_path, e))
        }
        _ => encode(&factory, &mut image, output, target, options.quality),
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| Error::io("не удалось создать изображение", path, e))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| Error::io("не удалось записать изображение", path, e))
}

fn read_tga(bytes: &[u8]) -> Result<Image> {
    if bytes.len() < 18 || bytes[1] != 0 || !matches!(bytes[2], 2 | 3) || bytes[17] & 0xc0 != 0 {
        return Err(Error::invalid(
            "TGA: только несжатые true-color 24/32-bit или grayscale 8-bit, без палитры",
        ));
    }
    let width = u32::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    let height = u32::from(u16::from_le_bytes([bytes[14], bytes[15]]));
    let size = pixel_bytes(width, height)?;
    let depth = bytes[16];
    if (bytes[2] == 2 && !matches!(depth, 24 | 32))
        || (bytes[2] == 3 && depth != 8)
        || (depth != 32 && bytes[17] & 15 != 0)
        || (depth == 32 && !matches!(bytes[17] & 15, 0 | 8))
    {
        return Err(Error::invalid("неподдерживаемая глубина/alpha TGA"));
    }
    let channels = usize::from(depth / 8);
    let offset = 18 + usize::from(bytes[0]);
    let data = bytes
        .get(offset..offset + size / 4 * channels)
        .ok_or_else(|| Error::invalid("обрезанные пиксели TGA"))?;
    let mut pixels = vec![0; size];
    for (index, source) in data.chunks_exact(channels).enumerate() {
        let x = index % width as usize;
        let y = index / width as usize;
        let x = if bytes[17] & 0x10 == 0 {
            x
        } else {
            width as usize - 1 - x
        };
        let y = if bytes[17] & 0x20 != 0 {
            y
        } else {
            height as usize - 1 - y
        };
        let index = (y * width as usize + x) * 4;
        let pixel = &mut pixels[index..index + 4];
        if depth == 8 {
            pixel[..3].fill(source[0]);
        } else {
            pixel[..3].copy_from_slice(&source[..3]);
        }
        pixel[3] = if depth == 32 && bytes[17] & 15 == 8 {
            source[3]
        } else {
            255
        };
    }
    Ok(Image {
        width,
        height,
        pixels,
    })
}
fn write_tga(image: &Image, path: &Path) -> Result<()> {
    let mut bytes = Vec::with_capacity(18 + image.pixels.len());
    bytes.extend_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend_from_slice(&(image.width as u16).to_le_bytes());
    bytes.extend_from_slice(&(image.height as u16).to_le_bytes());
    bytes.extend_from_slice(&[32, 0x28]);
    bytes.extend_from_slice(&image.pixels);
    write_new(path, &bytes)
}

struct PnmTokens<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl PnmTokens<'_> {
    fn token(&mut self) -> Result<&[u8]> {
        loop {
            while self
                .bytes
                .get(self.pos)
                .is_some_and(u8::is_ascii_whitespace)
            {
                self.pos += 1;
            }
            if self.bytes.get(self.pos) != Some(&b'#') {
                break;
            }
            while self.bytes.get(self.pos).is_some_and(|b| *b != b'\n') {
                self.pos += 1;
            }
        }
        let start = self.pos;
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| !b.is_ascii_whitespace() && *b != b'#')
        {
            self.pos += 1;
        }
        if self.pos == start || self.pos - start > 32 {
            return Err(Error::invalid("неверный PNM-заголовок/сэмпл"));
        }
        Ok(&self.bytes[start..self.pos])
    }
    fn number(&mut self) -> Result<u32> {
        let token = self.token()?;
        if !token.iter().all(u8::is_ascii_digit) {
            return Err(Error::invalid("PNM: ожидается неотрицательное целое число"));
        }
        std::str::from_utf8(token)
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::invalid("PNM: слишком большое число"))
    }
    fn binary(&mut self) -> Result<&[u8]> {
        let separator = self
            .bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| Error::invalid("нет пикселей PNM"))?;
        if !separator.is_ascii_whitespace() {
            return Err(Error::invalid("нет разделителя PNM"));
        }
        self.pos += 1;
        if separator == b'\r' && self.bytes.get(self.pos) == Some(&b'\n') {
            self.pos += 1;
        }
        Ok(&self.bytes[self.pos..])
    }
}

fn read_pnm(bytes: &[u8]) -> Result<Image> {
    let mut tokens = PnmTokens { bytes, pos: 0 };
    let kind = match tokens.token()? {
        b"P1" => 1,
        b"P2" => 2,
        b"P3" => 3,
        b"P4" => 4,
        b"P5" => 5,
        b"P6" => 6,
        _ => return Err(Error::invalid("ожидается P1–P6 (PBM/PGM/PPM), без PAM/PFM")),
    };
    let width = tokens.number()?;
    let height = tokens.number()?;
    let len = pixel_bytes(width, height)?;
    let maximum = if kind == 1 || kind == 4 {
        1
    } else {
        tokens.number()?
    };
    if !(1..=65535).contains(&maximum) {
        return Err(Error::invalid("PNM maxval: 1–65535"));
    }
    let channels = if kind == 3 || kind == 6 { 3 } else { 1 };
    let mut pixels = vec![0u8; len];
    let scale = |value: u32| -> Result<u8> {
        if value > maximum {
            return Err(Error::invalid("PNM: значение пикселя больше maxval"));
        }
        Ok(((value * 255 + maximum / 2) / maximum) as u8)
    };
    if kind <= 3 {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if channels == 3 {
                let red = scale(tokens.number()?)?;
                let green = scale(tokens.number()?)?;
                let blue = scale(tokens.number()?)?;
                pixel.copy_from_slice(&[blue, green, red, 255]);
            } else {
                let gray = scale(tokens.number()?)?;
                pixel[..3].fill(if kind == 1 { 255 - gray } else { gray });
                pixel[3] = 255;
            }
        }
        // Only whitespace/comments may follow a single image; concatenated images are rejected.
        loop {
            while bytes.get(tokens.pos).is_some_and(u8::is_ascii_whitespace) {
                tokens.pos += 1;
            }
            if bytes.get(tokens.pos) == Some(&b'#') {
                while bytes.get(tokens.pos).is_some_and(|b| *b != b'\n') {
                    tokens.pos += 1;
                }
            } else {
                break;
            }
        }
        if tokens.pos != bytes.len() {
            return Err(Error::invalid("лишние данные после PNM"));
        }
    } else {
        let data = tokens.binary()?;
        if kind == 4 {
            let row = (width as usize).div_ceil(8);
            if data.len() != row * height as usize {
                return Err(Error::invalid("неверная длина PBM"));
            }
            for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = index % width as usize;
                let y = index / width as usize;
                let black = (data[y * row + x / 8] >> (7 - x % 8)) & 1;
                pixel[..3].fill(if black == 1 { 0 } else { 255 });
                pixel[3] = 255;
            }
        } else {
            let sample_bytes = if maximum > 255 { 2 } else { 1 };
            if data.len() != len / 4 * channels * sample_bytes {
                return Err(Error::invalid("неверная длина PGM/PPM"));
            }
            let mut samples = data.chunks_exact(sample_bytes);
            let mut next = || -> Result<u8> {
                let sample = samples
                    .next()
                    .ok_or_else(|| Error::invalid("обрезанный PNM"))?;
                scale(if sample_bytes == 2 {
                    u32::from(u16::from_be_bytes([sample[0], sample[1]]))
                } else {
                    u32::from(sample[0])
                })
            };
            for pixel in pixels.as_chunks_mut::<4>().0 {
                if channels == 3 {
                    let red = next()?;
                    let green = next()?;
                    let blue = next()?;
                    pixel.copy_from_slice(&[blue, green, red, 255]);
                } else {
                    pixel[..3].fill(next()?);
                    pixel[3] = 255;
                }
            }
        }
    }
    Ok(Image {
        width,
        height,
        pixels,
    })
}

#[link(name = "ole32")]
unsafe extern "system" {
    unsafe fn CoInitializeEx(reserved: *const c_void, flags: u32) -> HResult;
    unsafe fn CoUninitialize();
    unsafe fn CoCreateInstance(
        class: *const Guid,
        outer: Raw,
        context: u32,
        iid: *const Guid,
        out: Out,
    ) -> HResult;
    unsafe fn PropVariantClear(value: *mut Variant) -> HResult;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ffi_layout_matches_x64_windows_sdk() {
        assert_eq!(size_of::<Variant>(), 24);
        assert_eq!(size_of::<Property>(), 40);
        assert_eq!(std::mem::offset_of!(FactoryVt, bitmap_memory), 20 * 8);
        assert_eq!(std::mem::offset_of!(DecoderVt, frame), 13 * 8);
        assert_eq!(std::mem::offset_of!(FrameVt, commit), 12 * 8);
        assert_eq!(std::mem::offset_of!(StreamVt, filename), 15 * 8);
    }
    #[test]
    fn tga_bottom_up_pixels_and_limits() {
        let mut tga = vec![0; 18];
        tga[2] = 2;
        tga[12] = 1;
        tga[14] = 2;
        tga[16] = 24;
        tga.extend_from_slice(&[255, 0, 0, 0, 0, 255]);
        let image = read_tga(&tga).unwrap();
        assert_eq!(image.pixels, [0, 0, 255, 255, 255, 0, 0, 255]);
        assert!(pixel_bytes(u32::MAX, 2).is_err());
        assert!(read_tga(&tga[..20]).is_err());
    }
    #[test]
    fn pnm_comments_binary_whitespace_and_bit_order_are_explicit() {
        assert_eq!(
            read_pnm(b"P3\n# comment\n1 1\n255\n200 40 80")
                .unwrap()
                .pixels,
            [80, 40, 200, 255]
        );
        assert_eq!(
            read_pnm(b"P6\n1 1\n255\n\x20\x0a\x23").unwrap().pixels,
            [35, 10, 32, 255]
        );
        assert_eq!(
            read_pnm(b"P5\n1 1\n65535\n\xff\xff").unwrap().pixels,
            [255; 4]
        );
        assert_eq!(
            read_pnm(b"P4\n2 1\n\x80").unwrap().pixels,
            [0, 0, 0, 255, 255, 255, 255, 255]
        );
        assert!(read_pnm(b"P3\n1 1\n1\n2 0 0").is_err());
        assert!(read_pnm(b"P6\n1 1\n255\n\0").is_err());
    }
}
