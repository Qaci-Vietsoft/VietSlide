//! Bounded microphone callback queue; recoverable, incremental PCM WAV files in the user profile.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use deckcraft_ui_egui::narration::Recorder;
use serde_json::{Value, json};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
const MAX_SAMPLES: usize = 64 * 1024 * 1024;
#[derive(Default)]
struct Meter {
    failed: AtomicBool,
    paused: AtomicBool,
    peak: AtomicU32,
    samples: AtomicU64,
}
struct Capture {
    stream: cpal::Stream,
    meter: Arc<Meter>,
    writer: JoinHandle<Result<(), String>>,
    path: PathBuf,
    rate: u32,
    channels: u16,
}
#[derive(Default)]
pub struct Microphone {
    capture: Option<Capture>,
    device: Option<usize>,
    finished: Option<PathBuf>,
    device_names: OnceLock<Vec<String>>,
    initial_paused: bool,
    /// Where drafts live; `None` is the profile's RecordingDrafts folder. Tests use a temp folder.
    dir: Option<PathBuf>,
}
fn append<T: Copy>(input: &[T], tx: &SyncSender<Vec<i16>>, m: &Meter, convert: impl Fn(T) -> i16) {
    if m.paused.load(Ordering::Relaxed) || m.failed.load(Ordering::Relaxed) {
        return;
    }
    let samples: Vec<_> = input.iter().copied().map(convert).collect();
    m.peak.store(samples.iter().map(|v| v.unsigned_abs() as u32).max().unwrap_or(0), Ordering::Relaxed);
    let count = samples.len() as u64;
    if tx.try_send(samples).is_err() {
        m.failed.store(true, Ordering::Relaxed);
    } else {
        m.samples.fetch_add(count, Ordering::Relaxed);
    }
}
fn drafts_dir(custom: Option<&Path>) -> Result<PathBuf, String> {
    let dir = match custom {
        Some(dir) => dir.to_path_buf(),
        None => crate::app_dirs::config_dir().ok_or("The user profile was not found")?.join("RecordingDrafts"),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("Recording error: {e}"))?;
    Ok(dir)
}
fn repair(path: &Path) -> Result<Vec<u8>, String> {
    let mut file = std::fs::OpenOptions::new().read(true).write(true).open(path).map_err(|e| format!("Recording error: {e}"))?;
    let len = file.metadata().map_err(|e| format!("Recording error: {e}"))?.len();
    if !(46..=(MAX_SAMPLES as u64 * 2 + 44)).contains(&len) {
        return Err("The recording is empty or over the 128 MB limit".into());
    }
    let mut header = [0; 44];
    file.read_exact(&mut header).map_err(|e| format!("Recording error: {e}"))?;
    if &header[..4] != b"RIFF" || &header[8..16] != b"WAVEfmt " || &header[36..40] != b"data" {
        return Err("The recording is not valid".into());
    }
    let block = u16::from_le_bytes([header[32], header[33]]) as u64;
    if block == 0 || block > 64 {
        return Err("The audio channels are not valid".into());
    }
    let size = (len - 44) / block * block;
    if size == 0 {
        return Err("The recording has no audio yet".into());
    }
    file.set_len(size + 44).map_err(|e| format!("Recording error: {e}"))?;
    file.seek(SeekFrom::Start(4)).map_err(|e| format!("Recording error: {e}"))?;
    file.write_all(&((size + 36) as u32).to_le_bytes()).map_err(|e| format!("Recording error: {e}"))?;
    file.seek(SeekFrom::Start(40)).map_err(|e| format!("Recording error: {e}"))?;
    file.write_all(&(size as u32).to_le_bytes()).map_err(|e| format!("Recording error: {e}"))?;
    file.sync_all().map_err(|e| format!("Recording error: {e}"))?;
    file.seek(SeekFrom::Start(0)).map_err(|e| format!("Recording error: {e}"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|e| format!("Recording error: {e}"))?;
    Ok(bytes)
}
pub(crate) fn wav(samples: &[i16], rate: u32, channels: u16) -> Result<Vec<u8>, String> {
    if rate == 0 || channels == 0 || samples.is_empty() || !samples.len().is_multiple_of(channels as usize) || samples.len() > MAX_SAMPLES {
        return Err("No complete microphone audio was captured".into());
    }
    let block = channels.checked_mul(2).ok_or("Invalid microphone channel count")?;
    let byte_rate = rate.checked_mul(u32::from(block)).ok_or("Invalid microphone sample rate")?;
    let size = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(size as usize + 44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(size + 36).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    bytes.extend_from_slice(&block.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&size.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    Ok(bytes)
}

fn write_stream(
    mut file: std::fs::File,
    rx: std::sync::mpsc::Receiver<Vec<i16>>,
    write_meter: Arc<Meter>,
    rate: u32,
    channels: u16,
    limit: usize,
) -> Result<(), String> {
    let mut count = 0usize;
    let mut synced = 0usize;
    for chunk in rx {
        count = count.checked_add(chunk.len()).ok_or("The recording is too large")?;
        if count > limit {
            write_meter.failed.store(true, Ordering::Relaxed);
            return Err("The recording reached the 128 MB limit; the partial recording was kept".into());
        }
        let bytes: Vec<u8> = chunk.iter().flat_map(|s| s.to_le_bytes()).collect();
        if let Err(e) = file.write_all(&bytes) {
            write_meter.failed.store(true, Ordering::Relaxed);
            return Err(e.to_string());
        }
        if count - synced >= rate as usize * channels as usize {
            if let Err(e) = file.sync_data() {
                write_meter.failed.store(true, Ordering::Relaxed);
                return Err(e.to_string());
            }
            synced = count;
        }
    }
    file.sync_all().map_err(|e| format!("Recording error: {e}"))
}
impl Microphone {
    fn seal(&mut self) -> Result<PathBuf, String> {
        let c = self.capture.take().ok_or("Recording has not started")?;
        drop(c.stream);
        c.writer.join().map_err(|_| "Could not finish the recording")??;
        Ok(c.path)
    }
}
impl Drop for Microphone {
    fn drop(&mut self) {
        self.preserve();
    }
}
impl Recorder for Microphone {
    fn devices(&self) -> Vec<String> {
        self.device_names
            .get_or_init(|| {
                cpal::default_host()
                    .input_devices()
                    .map(|d| d.map(|d| d.name().unwrap_or_else(|_| "Microphone".into())).collect())
                    .unwrap_or_default()
            })
            .clone()
    }
    fn refresh_devices(&mut self) {
        let _ = self.device_names.take();
    }
    fn configure(&mut self, device: Option<usize>) -> Result<(), String> {
        if self.capture.is_some() {
            return Err("Stop the recording before changing the microphone".into());
        }
        self.device = device;
        Ok(())
    }
    fn start_paused(&mut self, paused: bool) -> Result<(), String> {
        self.initial_paused = paused;
        let result = self.start();
        self.initial_paused = false;
        result
    }
    fn start(&mut self) -> Result<(), String> {
        if self.capture.is_some() {
            return Err("Recording is in progress".into());
        }
        let host = cpal::default_host();
        let device = match self.device {
            Some(i) => host.input_devices().map_err(|e| format!("Recording error: {e}"))?.nth(i),
            None => host.default_input_device(),
        }
        .ok_or("The selected microphone was not found")?;
        if let Some(index) = self.device
            && self.devices().get(index).is_none_or(|name| device.name().ok().as_ref() != Some(name))
        {
            self.refresh_devices();
            return Err("The microphone list changed; choose the microphone again".into());
        }
        let supported = device.default_input_config().map_err(|e| format!("Recording error: {e}"))?;
        let config: cpal::StreamConfig = supported.clone().into();
        let rate = config.sample_rate.0;
        let channels = config.channels;
        if !matches!(supported.sample_format(), cpal::SampleFormat::F32 | cpal::SampleFormat::I16 | cpal::SampleFormat::U16) {
            return Err("The microphone must support PCM F32/I16/U16".into());
        }
        let path =
            drafts_dir(self.dir.as_deref())?.join(format!("recording-{}-{}.wav", chrono::Utc::now().format("%Y%m%dT%H%M%S%.9f"), std::process::id()));
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&path).map_err(|e| format!("Recording error: {e}"))?;
        let mut header = wav(&vec![0; channels as usize], rate, channels)?;
        header.truncate(44);
        file.write_all(&header).map_err(|e| format!("Recording error: {e}"))?;
        let meter = Arc::new(Meter::default());
        meter.paused.store(self.initial_paused, Ordering::Relaxed);
        let status = meter.clone();
        let error_status = meter.clone();
        let (tx, rx) = sync_channel::<Vec<i16>>(16);
        let write_meter = meter.clone();
        let writer = std::thread::Builder::new()
            .name("vietslide-pcm-writer".into())
            .spawn(move || write_stream(file, rx, write_meter, rate, channels, MAX_SAMPLES))
            .map_err(|e| format!("Recording error: {e}"))?;
        let error = move |_: cpal::StreamError| {
            error_status.failed.store(true, Ordering::Relaxed);
        };
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                &config,
                move |input: &[f32], _| append(input, &tx, &status, |v| if v.is_finite() { (v.clamp(-1.0, 1.0) * 32767.0) as i16 } else { 0 }),
                error,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_input_stream(&config, move |input: &[i16], _| append(input, &tx, &status, |v| v), error, None),
            cpal::SampleFormat::U16 => device.build_input_stream(
                &config,
                move |input: &[u16], _| append(input, &tx, &status, |v| (i32::from(v) - 32768) as i16),
                error,
                None,
            ),
            _ => return Err("The microphone format is not supported".into()),
        }
        .map_err(|e| format!("Recording error: {e}"))?;
        stream.play().map_err(|e| format!("Recording error: {e}"))?;
        self.capture = Some(Capture { stream, meter, writer, path, rate, channels });
        Ok(())
    }
    fn finish(&mut self) -> Result<Vec<u8>, String> {
        let failed = self.failed();
        let path = self.seal()?;
        self.finished = Some(path.clone());
        if failed {
            return Err("The microphone disconnected or dropped samples; the partial recording was kept for recovery".into());
        }
        repair(&path)
    }
    fn cancel(&mut self) {
        let path = self.capture.as_ref().map(|c| c.path.clone());
        let _ = self.seal();
        if let Some(path) = path {
            let _ = std::fs::remove_file(path);
        }
    }
    fn preserve(&mut self) {
        let _ = self.seal();
    }
    /// The slide now holds the finished or recovered audio, so its draft goes (BUG-1198). Only
    /// the acknowledged file: a failed insertion never calls this and keeps the draft.
    fn committed(&mut self) {
        if let Some(path) = self.finished.take() {
            let _ = std::fs::remove_file(path);
        }
    }
    fn failed(&self) -> bool {
        self.capture.as_ref().is_some_and(|c| c.meter.failed.load(Ordering::Relaxed))
    }
    fn pause(&mut self, paused: bool) -> Result<(), String> {
        let c = self.capture.as_ref().ok_or("Recording has not started")?;
        c.meter.paused.store(paused, Ordering::Relaxed);
        c.meter.peak.store(0, Ordering::Relaxed);
        Ok(())
    }
    fn info(&self) -> Value {
        self.capture.as_ref().map(|c|json!({"paused":c.meter.paused.load(Ordering::Relaxed),"level":c.meter.peak.load(Ordering::Relaxed) as f32/32768.0,"seconds":c.meter.samples.load(Ordering::Relaxed) as f64/(c.rate as f64*c.channels as f64),"draft":c.path.file_name().and_then(|s|s.to_str())})).unwrap_or_else(||json!({"paused":false,"level":0.0,"seconds":0.0}))
    }
    fn drafts(&self) -> Vec<String> {
        let Ok(dir) = drafts_dir(self.dir.as_deref()) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut names: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|e| self.capture.as_ref().is_none_or(|c| c.path != e.path()))
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && e.metadata().is_ok_and(|m| m.len() > 44))
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.starts_with("recording-") && n.ends_with(".wav"))
            .collect();
        names.sort();
        names
    }
    fn recover(&mut self, id: &str) -> Result<Vec<u8>, String> {
        if !id.starts_with("recording-") || !id.ends_with(".wav") || id.contains(['/', '\\', ':']) || id.contains("..") {
            return Err("The recording id is not valid".into());
        }
        let path = drafts_dir(self.dir.as_deref())?.join(id);
        if self.capture.as_ref().is_some_and(|c| c.path == path)
            || std::fs::symlink_metadata(&path).map_err(|e| format!("Recording error: {e}"))?.file_type().is_symlink()
        {
            return Err("Could not recover this recording".into());
        }
        let bytes = repair(&path)?;
        self.finished = Some(path);
        Ok(bytes)
    }
}
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    #[test]
    fn recorded_pcm_is_a_playable_wave_and_partial_frames_are_rejected() {
        let bytes = wav(&[0, 1000, -1000, i16::MAX], 48000, 2).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize + 8, bytes.len());
        assert_eq!(&bytes[44..], &[0, 0, 232, 3, 24, 252, 255, 127]);
        assert!(wav(&[1], 48000, 2).is_err());
        let playable = wav(&[0; 4800], 48000, 1).unwrap();
        let mut session = deckcraft_engine::Session::with_new();
        let inserted = session
            .execute(
                "insert.audio",
                &serde_json::json!({
                    "name":"captured.wav", "data":deckcraft_engine::cmd::base64_encode(&playable)
                }),
            )
            .unwrap();
        assert_eq!(inserted["playable"], true);
        let meter = Meter::default();
        let (tx, _rx) = sync_channel(1);
        append(&[1i16, 2], &tx, &meter, |v| v);
        append(&[1i16, 2], &tx, &meter, |v| v);
        assert!(meter.failed.load(Ordering::Relaxed));
    }
    #[test]
    fn paused_samples_are_not_queued_and_crash_header_is_repaired() {
        let meter = Meter::default();
        meter.paused.store(true, Ordering::Relaxed);
        let (tx, rx) = sync_channel(1);
        append(&[1i16, 2], &tx, &meter, |v| v);
        assert!(rx.try_recv().is_err());
        assert_eq!(meter.samples.load(Ordering::Relaxed), 0);
        let dir = std::env::temp_dir().join(format!("vietslide-wave-repair-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("crashed.wav");
        let mut bytes = wav(&[0, 1, 2, 3], 48000, 2).unwrap();
        bytes[4..8].fill(0);
        bytes[40..44].fill(0);
        bytes.push(1);
        std::fs::write(&path, bytes).unwrap();
        let fixed = repair(&path).unwrap();
        assert_eq!(fixed.len(), 52);
        assert_eq!(u32::from_le_bytes(fixed[40..44].try_into().unwrap()), 8);
        assert!(deckcraft_media::audio::decode(&Arc::new(fixed)).is_ok());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn streaming_writer_survives_beyond_the_previous_memory_limit() {
        let dir = std::env::temp_dir().join(format!("vietslide-pcm-stream-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("large.wav");
        let mut file = std::fs::File::create(&path).unwrap();
        let mut header = wav(&[0], 48000, 1).unwrap();
        header.truncate(44);
        file.write_all(&header).unwrap();
        let (tx, rx) = sync_channel(2);
        let meter = Arc::new(Meter::default());
        let writer = std::thread::spawn(move || write_stream(file, rx, meter, 48000, 1, MAX_SAMPLES));
        for _ in 0..4200 {
            tx.send(vec![7i16; 4096]).unwrap();
        }
        drop(tx);
        writer.join().unwrap().unwrap();
        let bytes = repair(&path).unwrap();
        assert!(bytes.len() > 32 * 1024 * 1024);
        assert_eq!(bytes.len(), 44 + 4200 * 4096 * 2);
        assert_eq!(&bytes[44..48], &[7, 0, 7, 0]);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    /// BUG-1198: a committed draft is removed once; a draft whose insertion failed, and
    /// unrelated drafts, stay listed for recovery.
    #[test]
    fn a_committed_draft_is_removed_and_the_others_stay() {
        // A folder of its own: create_dir fails rather than share one with another test run.
        let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S%.9f");
        let dir = std::env::temp_dir().join(format!("vietslide-drafts-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let (a, b) = ("recording-20261220T000001.000000000-1.wav", "recording-20261220T000002.000000000-1.wav");
        for name in [a, b] {
            std::fs::write(dir.join(name), wav(&[0, 100, -100, 200], 16000, 1).unwrap()).unwrap();
        }
        let mut mic = Microphone::default();
        mic.dir = Some(dir.clone());
        assert_eq!(mic.drafts(), [a, b]);
        assert!(mic.recover(a).is_ok());
        mic.committed();
        assert_eq!(mic.drafts(), [b], "the inserted draft is gone, the other stays");
        mic.committed();
        assert_eq!(mic.drafts(), [b], "a second acknowledgement removes nothing");
        // Recovered, then the insertion failed: no acknowledgement, the draft stays.
        assert!(mic.recover(b).is_ok());
        assert_eq!(mic.drafts(), [b]);
        drop(mic);
        assert!(dir.join(b).is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
