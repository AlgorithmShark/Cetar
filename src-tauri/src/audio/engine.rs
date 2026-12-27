use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use crossbeam_channel::{bounded, unbounded, Receiver, Sender};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::HeapRb;
use serde::Serialize;

use crate::audio::cache::{ClipCache, DEFAULT_CACHE_MAX_BYTES};
use crate::audio::decoder::{decode_audio_file, generate_test_tone, DecodedClip};
use crate::audio::devices::{find_exact_output_device, find_input_device, find_output_device};
use crate::audio::mixer::{MixerCommand, VoiceMixer};
use crate::error::{AppError, AppResult};
use crate::library::PlayMode;
use crate::settings::Settings;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackEventPayload {
    pub sound_id: String,
    pub state: &'static str,
    pub active_sound_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceWarningPayload {
    pub message: String,
    pub device_name: String,
}

type PlaybackCallback = Arc<dyn Fn(PlaybackEventPayload) + Send + Sync>;
type DeviceWarningCallback = Arc<dyn Fn(DeviceWarningPayload) + Send + Sync>;

struct BusControls {
    monitor_gain_bits: AtomicU32,
    virtual_gain_bits: AtomicU32,
    mic_gain_bits: AtomicU32,
    monitor_muted: AtomicBool,
    virtual_muted: AtomicBool,
    mic_mix_enabled: AtomicBool,
}

impl BusControls {
    fn from_settings(settings: &Settings) -> Self {
        Self {
            monitor_gain_bits: AtomicU32::new(settings.master_volume.clamp(0.0, 1.0).to_bits()),
            virtual_gain_bits: AtomicU32::new(settings.virtual_volume.clamp(0.0, 1.0).to_bits()),
            mic_gain_bits: AtomicU32::new(settings.mic_volume.clamp(0.0, 1.0).to_bits()),
            monitor_muted: AtomicBool::new(settings.monitor_muted),
            virtual_muted: AtomicBool::new(settings.virtual_muted),
            mic_mix_enabled: AtomicBool::new(settings.mic_mix_enabled),
        }
    }

    fn update(&self, settings: &Settings) {
        self.monitor_gain_bits.store(
            settings.master_volume.clamp(0.0, 1.0).to_bits(),
            Ordering::Relaxed,
        );
        self.virtual_gain_bits.store(
            settings.virtual_volume.clamp(0.0, 1.0).to_bits(),
            Ordering::Relaxed,
        );
        self.mic_gain_bits.store(
            settings.mic_volume.clamp(0.0, 1.0).to_bits(),
            Ordering::Relaxed,
        );
        self.monitor_muted
            .store(settings.monitor_muted, Ordering::Relaxed);
        self.virtual_muted
            .store(settings.virtual_muted, Ordering::Relaxed);
        self.mic_mix_enabled
            .store(settings.mic_mix_enabled, Ordering::Relaxed);
    }
}

enum EngineThreadMsg {
    Reconfigure {
        monitor_device: Option<String>,
        virtual_device: Option<String>,
        mic_device: Option<String>,
        mic_mix_enabled: bool,
    },
    Play {
        sound_id: String,
        clip: Arc<DecodedClip>,
        volume: f32,
        play_mode: PlayMode,
        normalize: bool,
    },
    PlayTestTone {
        target: TestToneTarget,
    },
    StopSound {
        sound_id: String,
    },
    StopAll,
    VoiceFinished {
        sound_id: String,
    },
    MonitorStreamFailed {
        device_name: String,
    },
    VirtualStreamFailed {
        device_name: String,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum TestToneTarget {
    Monitor,
    Virtual,
}

pub struct AudioEngine {
    tx: Sender<EngineThreadMsg>,
    controls: Arc<BusControls>,
    cache: Mutex<ClipCache>,
    active_sounds: Arc<Mutex<HashSet<String>>>,
}

impl AudioEngine {
    pub fn start(
        initial_settings: &Settings,
        on_playback: PlaybackCallback,
        on_warning: DeviceWarningCallback,
    ) -> Self {
        let controls = Arc::new(BusControls::from_settings(initial_settings));
        let active_sounds = Arc::new(Mutex::new(HashSet::new()));
        let (tx, rx) = unbounded::<EngineThreadMsg>();

        let thread_controls = Arc::clone(&controls);
        let thread_active = Arc::clone(&active_sounds);
        let thread_tx = tx.clone();
        let initial_clone = initial_settings.clone();

        let _ = thread::Builder::new()
            .name("cetar-audio-supervisor".to_string())
            .spawn(move || {
                run_audio_supervisor(
                    rx,
                    thread_tx,
                    thread_controls,
                    thread_active,
                    initial_clone,
                    on_playback,
                    on_warning,
                );
            });

        Self {
            tx,
            controls,
            cache: Mutex::new(ClipCache::new(DEFAULT_CACHE_MAX_BYTES)),
            active_sounds,
        }
    }

    pub fn update_controls(&self, settings: &Settings) {
        self.controls.update(settings);
    }

    pub fn reconfigure_devices(&self, settings: &Settings) {
        self.controls.update(settings);
        let _ = self.tx.send(EngineThreadMsg::Reconfigure {
            monitor_device: settings.monitor_device.clone(),
            virtual_device: settings.virtual_device.clone(),
            mic_device: settings.mic_device.clone(),
            mic_mix_enabled: settings.mic_mix_enabled,
        });
    }

    pub fn load_or_decode(&self, sound_id: &str, path: &Path) -> AppResult<Arc<DecodedClip>> {
        if let Ok(mut guard) = self.cache.lock() {
            if let Some(hit) = guard.get(sound_id) {
                return Ok(hit);
            }
        }

        let clip = Arc::new(decode_audio_file(path)?);
        if let Ok(mut guard) = self.cache.lock() {
            guard.insert(sound_id.to_string(), Arc::clone(&clip));
        }
        Ok(clip)
    }

    pub fn evict_from_cache(&self, sound_id: &str) {
        if let Ok(mut guard) = self.cache.lock() {
            guard.remove(sound_id);
        }
    }

    pub fn play_clip(
        &self,
        sound_id: String,
        clip: Arc<DecodedClip>,
        volume: f32,
        play_mode: PlayMode,
        normalize: bool,
    ) -> AppResult<()> {
        self.tx
            .send(EngineThreadMsg::Play {
                sound_id,
                clip,
                volume,
                play_mode,
                normalize,
            })
            .map_err(|_| AppError::AudioDevice("Audio supervisor tidak aktif".into()))
    }

    pub fn stop_sound(&self, sound_id: String) -> AppResult<()> {
        self.tx
            .send(EngineThreadMsg::StopSound { sound_id })
            .map_err(|_| AppError::AudioDevice("Audio supervisor tidak aktif".into()))
    }

    pub fn stop_all(&self) -> AppResult<()> {
        self.tx
            .send(EngineThreadMsg::StopAll)
            .map_err(|_| AppError::AudioDevice("Audio supervisor tidak aktif".into()))
    }

    pub fn play_test_tone(&self, target: TestToneTarget) -> AppResult<()> {
        self.tx
            .send(EngineThreadMsg::PlayTestTone { target })
            .map_err(|_| AppError::AudioDevice("Audio supervisor tidak aktif".into()))
    }

    pub fn active_sound_ids(&self) -> Vec<String> {
        self.active_sounds
            .lock()
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }
}

struct ActiveStreams {
    monitor_stream: Option<Stream>,
    monitor_tx: Option<Sender<MixerCommand>>,
    virtual_stream: Option<Stream>,
    virtual_tx: Option<Sender<MixerCommand>>,
    mic_stream: Option<Stream>,
}

fn run_audio_supervisor(
    rx: Receiver<EngineThreadMsg>,
    self_tx: Sender<EngineThreadMsg>,
    controls: Arc<BusControls>,
    active_sounds: Arc<Mutex<HashSet<String>>>,
    initial: Settings,
    on_playback: PlaybackCallback,
    on_warning: DeviceWarningCallback,
) {
    let mut streams = build_streams(
        initial.monitor_device.as_deref(),
        initial.virtual_device.as_deref(),
        initial.mic_device.as_deref(),
        initial.mic_mix_enabled,
        &controls,
        &self_tx,
        &on_warning,
    );

    let mut current_virtual = initial.virtual_device;
    let mut current_mic = initial.mic_device;
    let mut current_mic_enabled = initial.mic_mix_enabled;

    while let Ok(msg) = rx.recv() {
        match msg {
            EngineThreadMsg::Reconfigure {
                monitor_device,
                virtual_device,
                mic_device,
                mic_mix_enabled,
            } => {
                current_virtual = virtual_device.clone();
                current_mic = mic_device.clone();
                current_mic_enabled = mic_mix_enabled;
                streams = build_streams(
                    monitor_device.as_deref(),
                    virtual_device.as_deref(),
                    mic_device.as_deref(),
                    mic_mix_enabled,
                    &controls,
                    &self_tx,
                    &on_warning,
                );
            }
            EngineThreadMsg::Play {
                sound_id,
                clip,
                volume,
                play_mode,
                normalize,
            } => {
                let was_playing = active_sounds
                    .lock()
                    .map(|s| s.contains(&sound_id))
                    .unwrap_or(false);

                let cmd = MixerCommand::Trigger {
                    sound_id: sound_id.clone(),
                    clip,
                    volume,
                    play_mode,
                    normalize,
                };
                if let Some(tx) = &streams.monitor_tx {
                    let _ = tx.try_send(cmd.clone());
                }
                if let Some(tx) = &streams.virtual_tx {
                    let _ = tx.try_send(cmd);
                }

                let is_toggle_stop =
                    matches!(play_mode, PlayMode::Toggle | PlayMode::Loop) && was_playing;
                let snapshot = update_active_set(&active_sounds, &sound_id, !is_toggle_stop);
                on_playback(PlaybackEventPayload {
                    sound_id,
                    state: if is_toggle_stop { "stopped" } else { "playing" },
                    active_sound_ids: snapshot,
                });
            }
            EngineThreadMsg::PlayTestTone { target } => {
                let tone = Arc::new(generate_test_tone(48_000, 350));
                let cmd = MixerCommand::Trigger {
                    sound_id: "__test_tone__".to_string(),
                    clip: tone,
                    volume: 0.7,
                    play_mode: PlayMode::Restart,
                    normalize: false,
                };
                match target {
                    TestToneTarget::Monitor => {
                        if let Some(tx) = &streams.monitor_tx {
                            let _ = tx.try_send(cmd);
                        }
                    }
                    TestToneTarget::Virtual => {
                        if let Some(tx) = &streams.virtual_tx {
                            let _ = tx.try_send(cmd);
                        }
                    }
                }
            }
            EngineThreadMsg::StopSound { sound_id } => {
                let cmd = MixerCommand::StopSound {
                    sound_id: sound_id.clone(),
                };
                if let Some(tx) = &streams.monitor_tx {
                    let _ = tx.try_send(cmd.clone());
                }
                if let Some(tx) = &streams.virtual_tx {
                    let _ = tx.try_send(cmd);
                }
                let snapshot = update_active_set(&active_sounds, &sound_id, false);
                on_playback(PlaybackEventPayload {
                    sound_id,
                    state: "stopped",
                    active_sound_ids: snapshot,
                });
            }
            EngineThreadMsg::StopAll => {
                if let Some(tx) = &streams.monitor_tx {
                    let _ = tx.try_send(MixerCommand::StopAll);
                }
                if let Some(tx) = &streams.virtual_tx {
                    let _ = tx.try_send(MixerCommand::StopAll);
                }
                if let Ok(mut guard) = active_sounds.lock() {
                    guard.clear();
                }
                on_playback(PlaybackEventPayload {
                    sound_id: String::new(),
                    state: "stopped",
                    active_sound_ids: Vec::new(),
                });
            }
            EngineThreadMsg::VoiceFinished { sound_id } => {
                if sound_id == "__test_tone__" {
                    continue;
                }
                let snapshot = update_active_set(&active_sounds, &sound_id, false);
                on_playback(PlaybackEventPayload {
                    sound_id,
                    state: "stopped",
                    active_sound_ids: snapshot,
                });
            }
            EngineThreadMsg::MonitorStreamFailed { device_name } => {
                on_warning(DeviceWarningPayload {
                    message: format!(
                        "Perangkat monitor \"{device_name}\" terputus — beralih otomatis ke perangkat default Windows."
                    ),
                    device_name,
                });
                streams = build_streams(
                    None,
                    current_virtual.as_deref(),
                    current_mic.as_deref(),
                    current_mic_enabled,
                    &controls,
                    &self_tx,
                    &on_warning,
                );
            }
            EngineThreadMsg::VirtualStreamFailed { device_name } => {
                on_warning(DeviceWarningPayload {
                    message: format!(
                        "Perangkat virtual mic \"{device_name}\" terputus. Periksa driver VB-CABLE di Pengaturan."
                    ),
                    device_name,
                });
                streams.virtual_stream = None;
                streams.virtual_tx = None;
                streams.mic_stream = None;
            }
        }
    }
}

fn update_active_set(
    active: &Arc<Mutex<HashSet<String>>>,
    sound_id: &str,
    playing: bool,
) -> Vec<String> {
    if let Ok(mut guard) = active.lock() {
        if playing {
            guard.insert(sound_id.to_string());
        } else {
            guard.remove(sound_id);
        }
        guard.iter().cloned().collect()
    } else {
        Vec::new()
    }
}

fn build_streams(
    monitor_device: Option<&str>,
    virtual_device: Option<&str>,
    mic_device: Option<&str>,
    mic_mix_enabled: bool,
    controls: &Arc<BusControls>,
    supervisor_tx: &Sender<EngineThreadMsg>,
    on_warning: &DeviceWarningCallback,
) -> ActiveStreams {
    let mut result = ActiveStreams {
        monitor_stream: None,
        monitor_tx: None,
        virtual_stream: None,
        virtual_tx: None,
        mic_stream: None,
    };

    // 1. Monitor output stream
    match find_output_device(monitor_device) {
        Ok((device, name, fell_back)) => {
            if fell_back {
                if let Some(requested) = monitor_device {
                    on_warning(DeviceWarningPayload {
                        message: format!(
                            "Perangkat monitor \"{requested}\" tidak ditemukan — menggunakan \"{name}\"."
                        ),
                        device_name: requested.to_string(),
                    });
                }
            }
            let (cmd_tx, cmd_rx) = bounded::<MixerCommand>(64);
            if let Ok(stream) = spawn_output_stream(
                &device,
                name,
                cmd_rx,
                Arc::clone(controls),
                false,
                None,
                None,
                supervisor_tx.clone(),
            ) {
                if stream.play().is_ok() {
                    result.monitor_stream = Some(stream);
                    result.monitor_tx = Some(cmd_tx);
                }
            }
        }
        Err(_) => {
            // Headless / CI environments without an audio device stay safe without crashing.
        }
    }

    // 2. Virtual mic output stream (VB-CABLE) + optional lock-free SPSC mic ring buffer
    if let Some(virtual_name) = virtual_device {
        if let Some(v_dev) = find_exact_output_device(virtual_name) {
            let (v_cmd_tx, v_cmd_rx) = bounded::<MixerCommand>(64);
            let mut mic_consumer = None;
            let mut mic_rate_holder = None;

            if mic_mix_enabled {
                if let Some((mic_dev, _mic_name)) = find_input_device(mic_device) {
                    if let Ok(in_cfg) = mic_dev.default_input_config() {
                        // ~100ms stereo ring buffer at 48kHz
                        let rb = HeapRb::<f32>::new(48_000 / 5 * 2);
                        let (prod, cons) = rb.split();
                        let in_rate = in_cfg.sample_rate().0;
                        if let Ok(mic_stream) = spawn_mic_input_stream(&mic_dev, in_cfg, prod) {
                            if mic_stream.play().is_ok() {
                                result.mic_stream = Some(mic_stream);
                                mic_consumer = Some(cons);
                                mic_rate_holder = Some(in_rate);
                            }
                        }
                    }
                }
            }

            if let Ok(v_stream) = spawn_output_stream(
                &v_dev,
                virtual_name.to_string(),
                v_cmd_rx,
                Arc::clone(controls),
                true,
                mic_consumer,
                mic_rate_holder,
                supervisor_tx.clone(),
            ) {
                if v_stream.play().is_ok() {
                    result.virtual_stream = Some(v_stream);
                    result.virtual_tx = Some(v_cmd_tx);
                }
            }
        } else {
            on_warning(DeviceWarningPayload {
                message: format!(
                    "Perangkat virtual mic \"{virtual_name}\" belum terdeteksi. Pastikan VB-CABLE aktif."
                ),
                device_name: virtual_name.to_string(),
            });
        }
    }

    result
}

#[allow(clippy::too_many_arguments)]
fn spawn_output_stream(
    device: &cpal::Device,
    device_name: String,
    cmd_rx: Receiver<MixerCommand>,
    controls: Arc<BusControls>,
    is_virtual_bus: bool,
    mut mic_cons: Option<ringbuf::HeapCons<f32>>,
    mic_sample_rate: Option<u32>,
    supervisor_tx: Sender<EngineThreadMsg>,
) -> AppResult<Stream> {
    let supported = device
        .default_output_config()
        .map_err(|e| AppError::AudioDevice(e.to_string()))?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let sample_rate = config.sample_rate.0;
    let channels = usize::from(config.channels);

    let err_tx = supervisor_tx.clone();
    let err_name = device_name;
    let err_fn = move |_err| {
        let msg = if is_virtual_bus {
            EngineThreadMsg::VirtualStreamFailed {
                device_name: err_name.clone(),
            }
        } else {
            EngineThreadMsg::MonitorStreamFailed {
                device_name: err_name.clone(),
            }
        };
        let _ = err_tx.try_send(msg);
    };

    let mut mixer = VoiceMixer::new(sample_rate, channels);
    // Pre-allocated scratch buffer for non-f32 host sample formats (no callback allocs)
    let mut f32_scratch = vec![0.0_f32; 8192];
    let mut mic_phase: f64 = 0.0;
    let mut last_mic = (0.0_f32, 0.0_f32);
    let mut next_mic = (0.0_f32, 0.0_f32);
    let mic_ratio =
        f64::from(mic_sample_rate.unwrap_or(sample_rate)) / f64::from(sample_rate.max(1));

    let mut render_f32 = move |out: &mut [f32]| {
        // Wait-free drain of commands from supervisor thread
        while let Ok(cmd) = cmd_rx.try_recv() {
            mixer.apply_command(cmd);
        }

        let bus_gain = f32::from_bits(if is_virtual_bus {
            controls.virtual_gain_bits.load(Ordering::Relaxed)
        } else {
            controls.monitor_gain_bits.load(Ordering::Relaxed)
        });
        let bus_muted = if is_virtual_bus {
            controls.virtual_muted.load(Ordering::Relaxed)
        } else {
            controls.monitor_muted.load(Ordering::Relaxed)
        };
        let mic_enabled = is_virtual_bus && controls.mic_mix_enabled.load(Ordering::Relaxed);
        let mic_gain = f32::from_bits(controls.mic_gain_bits.load(Ordering::Relaxed));

        let tx_done = &supervisor_tx;
        mixer.render_into(
            out,
            bus_gain,
            bus_muted,
            || {
                if !mic_enabled {
                    if let Some(cons) = mic_cons.as_mut() {
                        let _ = cons.try_pop();
                        let _ = cons.try_pop();
                    }
                    return (0.0, 0.0);
                }
                let Some(cons) = mic_cons.as_mut() else {
                    return (0.0, 0.0);
                };

                while mic_phase >= 1.0 {
                    mic_phase -= 1.0;
                    last_mic = next_mic;
                    let l = cons.try_pop().unwrap_or(0.0);
                    let r = cons.try_pop().unwrap_or(l);
                    next_mic = (l, r);
                }
                let frac = mic_phase as f32;
                let l = (last_mic.0 + (next_mic.0 - last_mic.0) * frac) * mic_gain;
                let r = (last_mic.1 + (next_mic.1 - last_mic.1) * frac) * mic_gain;
                mic_phase += mic_ratio;
                (l, r)
            },
            |finished_id| {
                if !is_virtual_bus {
                    let _ = tx_done.try_send(EngineThreadMsg::VoiceFinished {
                        sound_id: finished_id.to_string(),
                    });
                }
            },
        );
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                render_f32(data);
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &config,
            move |data: &mut [i16], _| {
                let len = data.len().min(f32_scratch.len());
                render_f32(&mut f32_scratch[..len]);
                for (dst, &src) in data[..len].iter_mut().zip(&f32_scratch[..len]) {
                    *dst = (src.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
                }
                for dst in &mut data[len..] {
                    *dst = 0;
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_output_stream(
            &config,
            move |data: &mut [u16], _| {
                let len = data.len().min(f32_scratch.len());
                render_f32(&mut f32_scratch[..len]);
                for (dst, &src) in data[..len].iter_mut().zip(&f32_scratch[..len]) {
                    *dst = (((src.clamp(-1.0, 1.0) + 1.0) * 0.5) * f32::from(u16::MAX)) as u16;
                }
                for dst in &mut data[len..] {
                    *dst = u16::MAX / 2;
                }
            },
            err_fn,
            None,
        ),
        other => {
            return Err(AppError::AudioDevice(format!(
                "Sample format tidak didukung: {other:?}"
            )));
        }
    }
    .map_err(|e| AppError::AudioDevice(e.to_string()))?;

    Ok(stream)
}

fn spawn_mic_input_stream(
    device: &cpal::Device,
    supported: cpal::SupportedStreamConfig,
    mut prod: ringbuf::HeapProd<f32>,
) -> AppResult<Stream> {
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = usize::from(config.channels).max(1);

    let err_fn = |_err| {};

    let stream = match format {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                for frame in data.chunks_exact(channels) {
                    let l = frame[0];
                    let r = if channels > 1 { frame[1] } else { l };
                    let _ = prod.try_push(l);
                    let _ = prod.try_push(r);
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                for frame in data.chunks_exact(channels) {
                    let l = f32::from(frame[0]) / f32::from(i16::MAX);
                    let r = if channels > 1 {
                        f32::from(frame[1]) / f32::from(i16::MAX)
                    } else {
                        l
                    };
                    let _ = prod.try_push(l);
                    let _ = prod.try_push(r);
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _| {
                for frame in data.chunks_exact(channels) {
                    let l = (f32::from(frame[0]) / f32::from(u16::MAX)) * 2.0 - 1.0;
                    let r = if channels > 1 {
                        (f32::from(frame[1]) / f32::from(u16::MAX)) * 2.0 - 1.0
                    } else {
                        l
                    };
                    let _ = prod.try_push(l);
                    let _ = prod.try_push(r);
                }
            },
            err_fn,
            None,
        ),
        other => {
            return Err(AppError::AudioDevice(format!(
                "Format input mikrofon tidak didukung: {other:?}"
            )));
        }
    }
    .map_err(|e| AppError::AudioDevice(e.to_string()))?;

    Ok(stream)
}
