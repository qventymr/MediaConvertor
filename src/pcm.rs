//! PCM WAV/AIFF conversion preserves samples and never synthesizes or re-encodes audio.

use crate::error::{Error, Result};

struct Audio<'a> {
    channels: u16,
    rate: u32,
    bits: u16,
    frames: u32,
    samples: &'a [u8],
}

fn u16_at(data: &[u8], offset: usize, big: bool) -> Result<u16> {
    let bytes: [u8; 2] = data
        .get(offset..offset + 2)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| Error::invalid("обрезанный PCM-заголовок"))?;
    Ok(if big {
        u16::from_be_bytes(bytes)
    } else {
        u16::from_le_bytes(bytes)
    })
}
fn u32_at(data: &[u8], offset: usize, big: bool) -> Result<u32> {
    let bytes: [u8; 4] = data
        .get(offset..offset + 4)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| Error::invalid("обрезанный PCM-заголовок"))?;
    Ok(if big {
        u32::from_be_bytes(bytes)
    } else {
        u32::from_le_bytes(bytes)
    })
}
fn chunks(data: &[u8], big: bool) -> Result<Vec<(&[u8], &[u8])>> {
    if data.len() < 12 || u32_at(data, 4, big)? as usize + 8 != data.len() {
        return Err(Error::invalid("длина WAV/AIFF не совпадает с заголовком"));
    }
    let mut offset = 12;
    let mut chunks = Vec::new();
    while offset < data.len() {
        let id = data
            .get(offset..offset + 4)
            .ok_or_else(|| Error::invalid("обрезанный PCM chunk"))?;
        let size = u32_at(data, offset + 4, big)? as usize;
        let end = offset
            .checked_add(8)
            .and_then(|v| v.checked_add(size))
            .filter(|v| *v <= data.len())
            .ok_or_else(|| Error::invalid("неверная длина PCM chunk"))?;
        chunks.push((id, &data[offset + 8..end]));
        offset = end + (size & 1);
        if chunks.len() > 4096 {
            return Err(Error::Limit("число PCM chunks".into()));
        }
    }
    if offset != data.len() {
        return Err(Error::invalid("нет выравнивающего байта PCM chunk"));
    }
    Ok(chunks)
}
fn one<'a>(chunks: &[(&[u8], &'a [u8])], id: &[u8]) -> Result<&'a [u8]> {
    let mut matches = chunks.iter().filter(|(name, _)| *name == id);
    let (_, data) = matches
        .next()
        .ok_or_else(|| Error::invalid("нет обязательного PCM chunk"))?;
    if matches.next().is_some() {
        return Err(Error::invalid("повторяющийся PCM chunk"));
    }
    Ok(data)
}
fn dimensions(channels: u16, rate: u32, bits: u16) -> Result<u32> {
    if !matches!(channels, 1 | 2)
        || !(1..=384_000).contains(&rate)
        || !matches!(bits, 8 | 16 | 24 | 32)
    {
        return Err(Error::invalid(
            "PCM: mono/stereo, целочисленные 8/16/24/32 bit, частота 1–384000 Гц; float и сжатие не поддерживаются",
        ));
    }
    Ok(u32::from(channels) * u32::from(bits / 8))
}
fn read_wav(data: &[u8]) -> Result<Audio<'_>> {
    if data.get(..4) != Some(b"RIFF") || data.get(8..12) != Some(b"WAVE") {
        return Err(Error::invalid("ожидается RIFF/WAVE PCM"));
    }
    let chunks = chunks(data, false)?;
    let fmt = one(&chunks, b"fmt ")?;
    let samples = one(&chunks, b"data")?;
    if u16_at(fmt, 0, false)? != 1 || !matches!(fmt.len(), 16 | 18) {
        return Err(Error::invalid(
            "поддерживается только WAVE_FORMAT_PCM (без Extensible/RF64/float)",
        ));
    }
    if fmt.len() == 18 && u16_at(fmt, 16, false)? != 0 {
        return Err(Error::invalid("неподдерживаемое расширение WAV fmt"));
    }
    let channels = u16_at(fmt, 2, false)?;
    let rate = u32_at(fmt, 4, false)?;
    let bits = u16_at(fmt, 14, false)?;
    let align = dimensions(channels, rate, bits)?;
    if u16_at(fmt, 12, false)? as u32 != align
        || u32_at(fmt, 8, false)? != rate * align
        || samples.is_empty()
        || !samples.len().is_multiple_of(align as usize)
    {
        return Err(Error::invalid("неверный размер/выравнивание PCM-сэмплов"));
    }
    Ok(Audio {
        channels,
        rate,
        bits,
        frames: (samples.len() / align as usize) as u32,
        samples,
    })
}
fn read_aiff(data: &[u8]) -> Result<Audio<'_>> {
    if data.get(..4) != Some(b"FORM") || data.get(8..12) != Some(b"AIFF") {
        return Err(Error::invalid("ожидается FORM/AIFF, без AIFC-сжатия"));
    }
    let chunks = chunks(data, true)?;
    let comm = one(&chunks, b"COMM")?;
    let sound = one(&chunks, b"SSND")?;
    if comm.len() != 18 || u32_at(sound, 0, true)? != 0 || u32_at(sound, 4, true)? != 0 {
        return Err(Error::invalid(
            "AIFF: COMM 18 байт, SSND offset/blockSize=0",
        ));
    }
    let channels = u16_at(comm, 0, true)?;
    let frames = u32_at(comm, 2, true)?;
    let bits = u16_at(comm, 6, true)?;
    let exponent = u16_at(comm, 8, true)?;
    if !(16383..=16401).contains(&exponent) {
        return Err(Error::invalid("неподдерживаемая частота AIFF"));
    }
    let mantissa = u64::from_be_bytes(
        comm[10..18]
            .try_into()
            .map_err(|_| Error::invalid("неверная частота AIFF"))?,
    );
    let shift = 63 - u32::from(exponent - 16383);
    if mantissa >> 63 != 1 || mantissa & ((1u64 << shift) - 1) != 0 {
        return Err(Error::invalid("частота AIFF должна быть целым числом"));
    }
    let rate =
        u32::try_from(mantissa >> shift).map_err(|_| Error::invalid("неверная частота AIFF"))?;
    let align = dimensions(channels, rate, bits)?;
    let samples = &sound[8..];
    if samples.is_empty() || samples.len() as u64 != u64::from(frames) * u64::from(align) {
        return Err(Error::invalid("число фреймов AIFF не совпадает с SSND"));
    }
    Ok(Audio {
        channels,
        rate,
        bits,
        frames,
        samples,
    })
}
pub(crate) fn convert(data: &[u8], source: &str) -> Result<Vec<u8>> {
    if data.len() as u64 > crate::convert::MAX_INPUT_BYTES {
        return Err(Error::Limit("размер PCM-аудио".into()));
    }
    let audio = if source == "WAV" {
        read_wav(data)?
    } else if source == "AIFF" {
        read_aiff(data)?
    } else {
        return Err(Error::Unsupported(source.into()));
    };
    let mut samples = audio.samples.to_vec();
    if audio.bits == 8 {
        for byte in &mut samples {
            *byte ^= 0x80;
        }
    } else {
        for sample in samples.chunks_exact_mut(usize::from(audio.bits / 8)) {
            sample.reverse();
        }
    }
    let mut result = Vec::with_capacity(samples.len() + 64);
    let size = u32::try_from(samples.len()).map_err(|_| Error::Limit("длина PCM-аудио".into()))?;
    let padding = size & 1;
    if source == "WAV" {
        result.extend_from_slice(b"FORM");
        result.extend_from_slice(&(46 + size + padding).to_be_bytes());
        result.extend_from_slice(b"AIFFCOMM");
        result.extend_from_slice(&18u32.to_be_bytes());
        result.extend_from_slice(&audio.channels.to_be_bytes());
        result.extend_from_slice(&audio.frames.to_be_bytes());
        result.extend_from_slice(&audio.bits.to_be_bytes());
        let log = 31 - audio.rate.leading_zeros();
        let exponent = (16383 + log) as u16;
        result.extend_from_slice(&exponent.to_be_bytes());
        result.extend_from_slice(&(u64::from(audio.rate) << (63 - log)).to_be_bytes());
        result.extend_from_slice(b"SSND");
        result.extend_from_slice(&(size + 8).to_be_bytes());
        result.extend_from_slice(&[0; 8]);
    } else {
        result.extend_from_slice(b"RIFF");
        result.extend_from_slice(&(36 + size + padding).to_le_bytes());
        result.extend_from_slice(b"WAVEfmt ");
        result.extend_from_slice(&16u32.to_le_bytes());
        result.extend_from_slice(&1u16.to_le_bytes());
        result.extend_from_slice(&audio.channels.to_le_bytes());
        result.extend_from_slice(&audio.rate.to_le_bytes());
        let align = u32::from(audio.channels) * u32::from(audio.bits / 8);
        result.extend_from_slice(&(audio.rate * align).to_le_bytes());
        result.extend_from_slice(&(align as u16).to_le_bytes());
        result.extend_from_slice(&audio.bits.to_le_bytes());
        result.extend_from_slice(b"data");
        result.extend_from_slice(&size.to_le_bytes());
    }
    result.extend_from_slice(&samples);
    if padding != 0 {
        result.push(0);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wav(bits: u16, samples: &[u8]) -> Vec<u8> {
        let mut result = Vec::new();
        let len = samples.len() as u32;
        let padding = len & 1;
        result.extend_from_slice(b"RIFF");
        result.extend_from_slice(&(36 + len + padding).to_le_bytes());
        result.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        result.extend_from_slice(&44100u32.to_le_bytes());
        result.extend_from_slice(&(44100 * u32::from(bits / 8)).to_le_bytes());
        result.extend_from_slice(&(bits / 8).to_le_bytes());
        result.extend_from_slice(&bits.to_le_bytes());
        result.extend_from_slice(b"data");
        result.extend_from_slice(&len.to_le_bytes());
        result.extend_from_slice(samples);
        if padding != 0 {
            result.push(0);
        }
        result
    }
    #[test]
    fn pcm_endianness_and_80_bit_rate_match_known_values() {
        let original = wav(16, &[0x34, 0x12, 0x00, 0x80, 0xff, 0x7f]);
        let aiff = convert(&original, "WAV").unwrap();
        assert_eq!(&aiff[28..38], &[0x40, 0x0e, 0xac, 0x44, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&aiff[54..], &[0x12, 0x34, 0x80, 0, 0x7f, 0xff]);
        assert_eq!(convert(&aiff, "AIFF").unwrap(), original);
    }
    #[test]
    fn signed_8_bit_samples_and_padding_are_preserved() {
        let original = wav(8, &[0, 128, 255]);
        let aiff = convert(&original, "WAV").unwrap();
        assert_eq!(&aiff[54..], &[128, 0, 127, 0]);
        assert_eq!(convert(&aiff, "AIFF").unwrap(), original);
        assert!(convert(&original[..original.len() - 1], "WAV").is_err());
    }
    #[test]
    fn float_compressed_and_corrupt_audio_are_rejected() {
        let mut invalid = wav(16, &[0, 0]);
        invalid[20] = 3;
        assert!(convert(&invalid, "WAV").is_err());
        assert!(convert(b"RIFFjunkWAVE", "WAV").is_err());
    }
}
