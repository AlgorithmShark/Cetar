use std::fs::File;
use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::error::{AppError, AppResult};

/// Decoded stereo interleaved f32 PCM clip with non-destructive loudness metadata.
#[derive(Debug, Clone)]
pub struct DecodedClip {
    /// Stereo interleaved samples `[L0, R0, L1, R1, ...]`.
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub duration_ms: u64,
    /// Non-destructive loudness normalization multiplier targeting -14 dBFS RMS with peak guard.
    pub normalize_gain: f32,
}

impl DecodedClip {
    pub fn memory_bytes(&self) -> usize {
        self.samples.len() * std::mem::size_of::<f32>()
    }

    pub fn frame_count(&self) -> usize {
        self.samples.len() / 2
    }
}

/// Computes a non-destructive gain multiplier targeting -14 dBFS RMS (~0.20 linear)
/// while clamping peak excursion below 0.95 to prevent hard digital clipping.
pub fn compute_normalize_gain(stereo_samples: &[f32]) -> f32 {
    if stereo_samples.is_empty() {
        return 1.0;
    }

    let mut sum_sq: f64 = 0.0;
    let mut peak: f32 = 0.0;
    for &sample in stereo_samples {
        let abs = sample.abs();
        if abs > peak {
            peak = abs;
        }
        sum_sq += f64::from(sample) * f64::from(sample);
    }

    let rms = (sum_sq / stereo_samples.len() as f64).sqrt() as f32;
    if rms < 1e-5 || peak < 1e-5 {
        return 1.0;
    }

    // -14 dBFS linear target ≈ 10^(-14/20) ≈ 0.1995
    let target_rms = 0.1995_f32;
    let desired = (target_rms / rms).clamp(0.15, 6.0);
    let max_safe_gain = 0.95 / peak;
    desired.min(max_safe_gain).clamp(0.1, 6.0)
}

pub fn decode_audio_file(path: &Path) -> AppResult<DecodedClip> {
    let file = File::open(path).map_err(|e| {
        AppError::DecodeFailed(format!("Tidak dapat membuka {}: {e}", path.display()))
    })?;

    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_ascii_lowercase());
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| {
            AppError::DecodeFailed(format!(
                "Format tidak valid atau file rusak ({}): {e}",
                path.display()
            ))
        })?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| AppError::DecodeFailed("Track audio tidak ditemukan di file".into()))?;

    let track_id = track.id;
    let codec_params = track.codec_params.clone();
    let mut sample_rate = codec_params.sample_rate.unwrap_or(48_000);

    let mut decoder = symphonia::default::get_codecs()
        .make(&codec_params, &DecoderOptions::default())
        .map_err(|e| AppError::DecodeFailed(format!("Codec audio tidak didukung: {e}")))?;

    let mut stereo_samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(err) => {
                return Err(AppError::DecodeFailed(format!(
                    "Stream audio rusak saat membaca paket: {err}"
                )));
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => {
                return Err(AppError::DecodeFailed(format!("Gagal decode paket: {err}")));
            }
        };

        let spec = *decoded.spec();
        sample_rate = spec.rate;
        let channels = spec.channels.count();
        if channels == 0 {
            continue;
        }

        let buf = sample_buf
            .get_or_insert_with(|| SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
        buf.copy_interleaved_ref(decoded);
        let interleaved = buf.samples();

        match channels {
            1 => {
                stereo_samples.reserve(interleaved.len() * 2);
                for &s in interleaved {
                    stereo_samples.push(s);
                    stereo_samples.push(s);
                }
            }
            2 => {
                stereo_samples.extend_from_slice(interleaved);
            }
            n => {
                let frames = interleaved.len() / n;
                stereo_samples.reserve(frames * 2);
                for frame in interleaved.chunks_exact(n) {
                    stereo_samples.push(frame[0]);
                    stereo_samples.push(frame[1]);
                }
            }
        }
    }

    if stereo_samples.is_empty() {
        return Err(AppError::DecodeFailed(
            "File audio tidak berisi sampel suara".into(),
        ));
    }

    let frames = stereo_samples.len() / 2;
    let duration_ms = ((frames as u128 * 1000) / u128::from(sample_rate.max(1))) as u64;
    let normalize_gain = compute_normalize_gain(&stereo_samples);

    Ok(DecodedClip {
        samples: stereo_samples,
        sample_rate,
        duration_ms,
        normalize_gain,
    })
}

/// Generates a short 440Hz stereo test tone for device verification.
pub fn generate_test_tone(sample_rate: u32, duration_ms: u64) -> DecodedClip {
    let frames = ((u64::from(sample_rate) * duration_ms) / 1000) as usize;
    let mut samples = Vec::with_capacity(frames * 2);
    let freq = 440.0_f32;
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        let env = if i < 480 {
            i as f32 / 480.0
        } else if frames.saturating_sub(i) < 960 {
            frames.saturating_sub(i) as f32 / 960.0
        } else {
            1.0
        };
        let v = (2.0 * std::f32::consts::PI * freq * t).sin() * 0.22 * env;
        samples.push(v);
        samples.push(v);
    }

    DecodedClip {
        samples,
        sample_rate,
        duration_ms,
        normalize_gain: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn write_test_wav(sample_rate: u32, samples: &[i16]) -> NamedTempFile {
        let mut f = tempfile::Builder::new()
            .suffix(".wav")
            .tempfile()
            .expect("tempfile");
        let data_bytes = (samples.len() * 2) as u32;
        let riff_size = 36 + data_bytes;
        let byte_rate = sample_rate * 2;

        f.write_all(b"RIFF").expect("riff");
        f.write_all(&riff_size.to_le_bytes()).expect("size");
        f.write_all(b"WAVE").expect("wave");
        f.write_all(b"fmt ").expect("fmt");
        f.write_all(&16u32.to_le_bytes()).expect("fmt len");
        f.write_all(&1u16.to_le_bytes()).expect("pcm");
        f.write_all(&1u16.to_le_bytes()).expect("mono");
        f.write_all(&sample_rate.to_le_bytes()).expect("sr");
        f.write_all(&byte_rate.to_le_bytes()).expect("br");
        f.write_all(&2u16.to_le_bytes()).expect("align");
        f.write_all(&16u16.to_le_bytes()).expect("bits");
        f.write_all(b"data").expect("data");
        f.write_all(&data_bytes.to_le_bytes()).expect("data bytes");
        for s in samples {
            f.write_all(&s.to_le_bytes()).expect("sample");
        }
        f.flush().expect("flush");
        f
    }

    #[test]
    fn decodes_valid_wav_and_computes_normalize_gain() {
        let sr = 48_000u32;
        let pcm: Vec<i16> = (0..4800)
            .map(|i| {
                let t = i as f32 / sr as f32;
                ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * 4000.0) as i16
            })
            .collect();
        let file = write_test_wav(sr, &pcm);
        let clip = decode_audio_file(file.path()).expect("decode wav");
        assert_eq!(clip.sample_rate, 48_000);
        assert_eq!(clip.duration_ms, 100);
        assert_eq!(clip.frame_count(), 4800);
        assert!(clip.normalize_gain > 1.2);
    }

    #[test]
    fn rejects_corrupt_file() {
        let mut f = tempfile::Builder::new()
            .suffix(".mp3")
            .tempfile()
            .expect("tmp");
        f.write_all(b"not valid audio bytes").expect("write");
        assert!(decode_audio_file(f.path()).is_err());
    }
}
