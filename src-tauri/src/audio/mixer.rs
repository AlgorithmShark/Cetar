use std::sync::Arc;

use crate::audio::decoder::DecodedClip;
use crate::library::PlayMode;

pub const MAX_VOICES: usize = 32;

#[derive(Debug, Clone)]
pub enum MixerCommand {
    Trigger {
        sound_id: String,
        clip: Arc<DecodedClip>,
        volume: f32,
        play_mode: PlayMode,
        normalize: bool,
    },
    StopSound {
        sound_id: String,
    },
    StopAll,
}

#[derive(Debug, Clone)]
pub struct ActiveVoice {
    pub sound_id: String,
    pub clip: Arc<DecodedClip>,
    /// Fractional stereo frame cursor in source clip sample-rate domain.
    pub position_frames: f64,
    pub gain: f32,
    pub looping: bool,
}

/// Real-time lock-free, zero-allocation audio mixer for output callbacks.
/// Pre-allocates fixed voice slots (`MAX_VOICES`) so `render_into` never allocates on the heap.
pub struct VoiceMixer {
    voices: [Option<ActiveVoice>; MAX_VOICES],
    output_sample_rate: u32,
    output_channels: usize,
}

impl VoiceMixer {
    pub fn new(output_sample_rate: u32, output_channels: usize) -> Self {
        Self {
            voices: std::array::from_fn(|_| None),
            output_sample_rate: output_sample_rate.max(8_000),
            output_channels: output_channels.max(1),
        }
    }

    pub fn apply_command(&mut self, cmd: MixerCommand) {
        match cmd {
            MixerCommand::Trigger {
                sound_id,
                clip,
                volume,
                play_mode,
                normalize,
            } => {
                let gain =
                    volume.clamp(0.0, 1.0) * if normalize { clip.normalize_gain } else { 1.0 };

                match play_mode {
                    PlayMode::Toggle => {
                        if self.stop_sound(&sound_id) {
                            return;
                        }
                        self.push_voice(ActiveVoice {
                            sound_id,
                            clip,
                            position_frames: 0.0,
                            gain,
                            looping: false,
                        });
                    }
                    PlayMode::Loop => {
                        if self.stop_sound(&sound_id) {
                            return;
                        }
                        self.push_voice(ActiveVoice {
                            sound_id,
                            clip,
                            position_frames: 0.0,
                            gain,
                            looping: true,
                        });
                    }
                    PlayMode::Restart | PlayMode::Hold => {
                        self.stop_sound(&sound_id);
                        self.push_voice(ActiveVoice {
                            sound_id,
                            clip,
                            position_frames: 0.0,
                            gain,
                            looping: false,
                        });
                    }
                    PlayMode::Overlap => {
                        self.push_voice(ActiveVoice {
                            sound_id,
                            clip,
                            position_frames: 0.0,
                            gain,
                            looping: false,
                        });
                    }
                }
            }
            MixerCommand::StopSound { sound_id } => {
                self.stop_sound(&sound_id);
            }
            MixerCommand::StopAll => {
                self.voices.fill(None);
            }
        }
    }

    pub fn active_count(&self) -> usize {
        self.voices.iter().filter(|s| s.is_some()).count()
    }

    fn stop_sound(&mut self, sound_id: &str) -> bool {
        let mut stopped = false;
        for slot in &mut self.voices {
            if let Some(voice) = slot {
                if voice.sound_id == sound_id {
                    *slot = None;
                    stopped = true;
                }
            }
        }
        stopped
    }

    fn push_voice(&mut self, voice: ActiveVoice) {
        if let Some(empty) = self.voices.iter_mut().find(|slot| slot.is_none()) {
            *empty = Some(voice);
            return;
        }
        // Voice stealing: replace slot 0 if all 32 voices are busy (never allocates).
        self.voices[0] = Some(voice);
    }

    /// Mixes active voices (plus optional mono/stereo mic passthrough sample supplier)
    /// into `output` with linear resampling and soft limiting.
    /// Zero allocations, zero locks, zero I/O.
    pub fn render_into<F>(
        &mut self,
        output: &mut [f32],
        bus_gain: f32,
        bus_muted: bool,
        mut next_mic_stereo: F,
        mut on_voice_finished: impl FnMut(&str),
    ) where
        F: FnMut() -> (f32, f32),
    {
        let channels = self.output_channels;
        let frames = output.len() / channels;
        let out_rate = f64::from(self.output_sample_rate);
        let gain_mult = if bus_muted {
            0.0
        } else {
            bus_gain.clamp(0.0, 1.5)
        };

        for frame_idx in 0..frames {
            let (mic_l, mic_r) = next_mic_stereo();
            let mut sum_l = mic_l;
            let mut sum_r = mic_r;

            for slot in &mut self.voices {
                let mut finished = false;
                if let Some(voice) = slot.as_mut() {
                    let clip_frames = voice.clip.frame_count();
                    if clip_frames == 0 {
                        finished = true;
                    } else {
                        let idx0 = voice.position_frames as usize;
                        if idx0 >= clip_frames {
                            if voice.looping {
                                voice.position_frames = 0.0;
                            } else {
                                finished = true;
                            }
                        }

                        if !finished {
                            let idx0 = voice.position_frames as usize;
                            let idx1 = if idx0 + 1 < clip_frames {
                                idx0 + 1
                            } else if voice.looping {
                                0
                            } else {
                                idx0
                            };
                            let frac = (voice.position_frames - idx0 as f64) as f32;

                            let s = &voice.clip.samples;
                            let l0 = s[idx0 * 2];
                            let r0 = s[idx0 * 2 + 1];
                            let l1 = s[idx1 * 2];
                            let r1 = s[idx1 * 2 + 1];

                            let sample_l = (l0 + (l1 - l0) * frac) * voice.gain * gain_mult;
                            let sample_r = (r0 + (r1 - r0) * frac) * voice.gain * gain_mult;

                            sum_l += sample_l;
                            sum_r += sample_r;

                            let step = f64::from(voice.clip.sample_rate) / out_rate;
                            voice.position_frames += step;
                            if voice.position_frames >= clip_frames as f64 {
                                if voice.looping {
                                    voice.position_frames -= clip_frames as f64;
                                } else {
                                    finished = true;
                                }
                            }
                        }
                    }
                }

                if finished {
                    if let Some(done) = slot.take() {
                        on_voice_finished(&done.sound_id);
                    }
                }
            }

            let out_l = soft_clip(sum_l);
            let out_r = soft_clip(sum_r);
            let base = frame_idx * channels;
            if channels == 1 {
                output[base] = (out_l + out_r) * 0.5;
            } else {
                output[base] = out_l;
                output[base + 1] = out_r;
                for extra in 2..channels {
                    output[base + extra] = 0.0;
                }
            }
        }
    }
}

#[inline]
pub fn soft_clip(sample: f32) -> f32 {
    if sample.abs() <= 0.95 {
        sample
    } else {
        sample.tanh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn constant_clip(val: f32, frames: usize, sample_rate: u32) -> Arc<DecodedClip> {
        let mut samples = Vec::with_capacity(frames * 2);
        for _ in 0..frames {
            samples.push(val);
            samples.push(val);
        }
        Arc::new(DecodedClip {
            samples,
            sample_rate,
            duration_ms: ((frames as u64 * 1000) / u64::from(sample_rate)).max(1),
            normalize_gain: 1.0,
        })
    }

    #[test]
    fn mixes_overlap_and_mic_passthrough_with_soft_clip() {
        let mut mixer = VoiceMixer::new(48_000, 2);
        let clip = constant_clip(0.4, 8, 48_000);
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "s1".into(),
            clip: Arc::clone(&clip),
            volume: 1.0,
            play_mode: PlayMode::Overlap,
            normalize: false,
        });
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "s1".into(),
            clip,
            volume: 1.0,
            play_mode: PlayMode::Overlap,
            normalize: false,
        });
        assert_eq!(mixer.active_count(), 2);

        let mut out = vec![0.0; 8];
        mixer.render_into(&mut out, 1.0, false, || (0.1, 0.1), |_| {});
        // 0.4 + 0.4 + 0.1 = 0.9 (under 0.95 threshold, linear sum)
        assert!((out[0] - 0.9).abs() < 1e-4);
        assert!((out[1] - 0.9).abs() < 1e-4);
    }

    #[test]
    fn toggle_and_stop_all_and_resampling_work() {
        let mut mixer = VoiceMixer::new(48_000, 2);
        // 24kHz clip of 4 frames should play over 8 frames at 48kHz
        let clip = constant_clip(0.5, 4, 24_000);
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "t1".into(),
            clip: Arc::clone(&clip),
            volume: 1.0,
            play_mode: PlayMode::Toggle,
            normalize: false,
        });
        assert_eq!(mixer.active_count(), 1);

        let mut finished = Vec::new();
        let mut buf = vec![0.0; 16]; // 8 stereo frames
        mixer.render_into(
            &mut buf,
            1.0,
            false,
            || (0.0, 0.0),
            |id| {
                finished.push(id.to_string());
            },
        );
        assert_eq!(finished, vec!["t1"]);
        assert_eq!(mixer.active_count(), 0);

        // Toggle on, then toggle off
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "t1".into(),
            clip: Arc::clone(&clip),
            volume: 1.0,
            play_mode: PlayMode::Toggle,
            normalize: false,
        });
        assert_eq!(mixer.active_count(), 1);
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "t1".into(),
            clip,
            volume: 1.0,
            play_mode: PlayMode::Toggle,
            normalize: false,
        });
        assert_eq!(mixer.active_count(), 0);
    }

    #[test]
    fn loop_mode_wraps_until_stopped() {
        let mut mixer = VoiceMixer::new(48_000, 2);
        let clip = constant_clip(0.25, 4, 48_000);
        mixer.apply_command(MixerCommand::Trigger {
            sound_id: "loop1".into(),
            clip,
            volume: 1.0,
            play_mode: PlayMode::Loop,
            normalize: false,
        });
        let mut buf = vec![0.0; 24]; // 12 frames > 4 frame clip
        let mut finished_count = 0;
        mixer.render_into(
            &mut buf,
            1.0,
            false,
            || (0.0, 0.0),
            |_| {
                finished_count += 1;
            },
        );
        assert_eq!(finished_count, 0);
        assert_eq!(mixer.active_count(), 1);

        mixer.apply_command(MixerCommand::StopAll);
        assert_eq!(mixer.active_count(), 0);
    }
}
