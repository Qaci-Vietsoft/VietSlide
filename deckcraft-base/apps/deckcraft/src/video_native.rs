//! Windows Media Foundation encoding through the MIT windows-capture safe API.
use windows_capture::encoder::{AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoSettingsBuilder, VideoSettingsSubType};

pub fn encoder(path: &std::path::Path, width: u32, height: u32, fps: u32, audio: bool) -> Result<VideoEncoder, String> {
    VideoEncoder::new(
        VideoSettingsBuilder::new(width, height).sub_type(VideoSettingsSubType::H264).frame_rate(fps).bitrate(4_000_000),
        AudioSettingsBuilder::new().disabled(!audio).sample_rate(48000).channel_count(2).bit_per_sample(16),
        ContainerSettingsBuilder::new(),
        path,
    )
    .map_err(|e| format!("Lỗi xử lý video: {e}"))
}

use deckcraft_engine::model::{Presentation, Shape, ShapeKind};
use deckcraft_ui_egui::video_job::Backend;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct NativeVideo {
    job: Option<Job>,
}
struct Job {
    cancel: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    state: Arc<Mutex<Value>>,
    worker: std::thread::JoinHandle<()>,
}
impl Drop for NativeVideo {
    fn drop(&mut self) {
        if let Some(j) = &self.job {
            j.cancel.store(true, Ordering::Relaxed);
        }
    }
}
impl Backend for NativeVideo {
    fn start(&mut self, doc: Arc<Presentation>, p: &Value) -> Result<Value, String> {
        if self.job.as_ref().is_some_and(|j| !j.worker.is_finished()) {
            return Err("Đang có tác vụ video".into());
        }
        if self.job.as_ref().is_some_and(|j| j.worker.is_finished())
            && let Some(j) = self.job.take()
        {
            let _ = j.worker.join();
        }
        if p.get("audio").is_some() {
            return Err("Chèn âm thanh vào slide trước khi xuất MP4; không nhận đường dẫn audio riêng".into());
        }
        if p.get("width").is_some_and(|v| v.as_u64().is_none())
            || p.get("fps").is_some_and(|v| v.as_u64().is_none())
            || p.get("secondsPerSlide").is_some_and(|v| v.as_f64().is_none())
        {
            return Err("Kích thước, fps và thời lượng phải là số hợp lệ".into());
        }
        if p.get("path").is_some_and(|v| !v.is_string())
            || ["useTimings", "narration", "includeHidden"].iter().any(|k| p.get(*k).is_some_and(|v| !v.is_boolean()))
        {
            return Err("Đường dẫn phải là chuỗi và các tùy chọn phải là true/false".into());
        }
        let path = match p["path"].as_str() {
            Some(path) => PathBuf::from(path),
            None => rfd::FileDialog::new().add_filter("MP4", &["mp4"]).set_file_name("VietSlide.mp4").save_file().ok_or("Đã hủy chọn tệp")?,
        };
        deckcraft_engine::file_access::check_write_path(&path)?;
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("mp4")) {
            return Err("Chọn tệp .mp4".into());
        }
        if path.exists() {
            return Err("Tệp đã tồn tại; chọn tên mới để bảo toàn bản cũ".into());
        }
        let screen = p["screen"] == true;
        if screen && p["consent"] != true {
            return Err("Cần đồng ý quay màn hình".into());
        }
        let width = p["width"].as_u64().unwrap_or(1280);
        let fps = p["fps"].as_u64().unwrap_or(10);
        let seconds = p["secondsPerSlide"].as_f64().unwrap_or(5.0);
        if !(320..=1920).contains(&width) || !width.is_multiple_of(2) || !(1..=30).contains(&fps) || !(0.1..=600.0).contains(&seconds) {
            return Err("Video cần rộng 320–1920 px (số chẵn), 1–30 fps, 0.1–600 giây/trang".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(json!({"available":true,"running":true,"screen":screen,"progress":0.0,"message":"Đang chuẩn bị video"})));
        let c = cancel.clone();
        let t = stop.clone();
        let progress = state.clone();
        let options = p.clone();
        let worker = std::thread::spawn(move || {
            let temp = path.with_file_name(format!(
                ".vietslide-video-{}-{}.mp4",
                std::process::id(),
                chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
            ));
            let result = (|| -> Result<(), String> {
                let _com = winsafe::CoInitializeEx(winsafe::co::COINIT::MULTITHREADED).map_err(|e| format!("Lỗi xử lý video: {e}"))?;
                if screen {
                    record_screen(&temp, c.clone(), t, progress.clone())?;
                } else {
                    export_slides(&doc, &temp, VideoOptions { width: width as u32, fps: fps as u32, seconds }, &options, &c, &progress)?;
                }
                if c.load(Ordering::Relaxed) {
                    return Err("Đã hủy; tệp đích không thay đổi".into());
                }
                // Hard link publishes without replacing a file another process created meanwhile.
                std::fs::hard_link(&temp, &path).map_err(|e| format!("Không thể lưu MP4: {e}"))?;
                Ok(())
            })();
            let _ = std::fs::remove_file(&temp);
            if let Ok(mut state) = progress.lock() {
                *state = json!({"available":true,"running":false,"progress":if result.is_ok(){1.0}else{0.0},"path":path,"success":result.is_ok(),"message":result.err().unwrap_or_else(||"Đã lưu MP4".into())});
            }
        });
        self.job = Some(Job { cancel, stop, state, worker });
        Ok(json!({"started":true,"screen":screen}))
    }
    fn status(&self) -> Value {
        self.job.as_ref().and_then(|j| j.state.lock().ok().map(|s| s.clone())).unwrap_or_else(|| json!({"available":true,"running":false}))
    }
    fn cancel(&mut self) {
        if let Some(j) = &self.job {
            j.cancel.store(true, Ordering::Relaxed);
        }
    }
    fn stop(&mut self) {
        if let Some(j) = &self.job {
            j.stop.store(true, Ordering::Relaxed);
        }
    }
}
fn clips(shapes: &[Shape], out: &mut Vec<deckcraft_engine::model::MediaClip>) {
    for s in shapes {
        match &s.kind {
            ShapeKind::Media(c) => out.push(c.clone()),
            ShapeKind::Group { children, .. } => clips(children, out),
            _ => {}
        }
    }
}
struct Sound {
    pcm: deckcraft_media::audio::Pcm,
    clip: deckcraft_engine::model::MediaClip,
}
#[derive(Clone, Copy)]
struct VideoOptions {
    width: u32,
    fps: u32,
    seconds: f64,
}
fn hidden_speakers(shapes: &[Shape], out: &mut Vec<deckcraft_engine::model::ShapeId>) {
    for shape in shapes {
        match &shape.kind {
            ShapeKind::Media(c) if !c.video && c.hide_while_not_playing => out.push(shape.id),
            ShapeKind::Group { children, .. } => hidden_speakers(children, out),
            _ => {}
        }
    }
}
fn export_slides(
    doc: &Presentation,
    path: &Path,
    options: VideoOptions,
    p: &Value,
    cancel: &AtomicBool,
    progress: &Mutex<Value>,
) -> Result<(), String> {
    let VideoOptions { width, fps, seconds } = options;
    if !doc.slide_size.width.is_finite() || !doc.slide_size.height.is_finite() || doc.slide_size.width <= 0.0 || doc.slide_size.height <= 0.0 {
        return Err("Kích thước slide không hợp lệ".into());
    }
    let h = (width as f64 * doc.slide_size.height / doc.slide_size.width).round() as u32;
    let height = (h / 2 * 2).max(2);
    if height > 1920 || doc.slides.is_empty() {
        return Err("Kích thước slide không hợp lệ".into());
    }
    let slides: Vec<_> = doc.slides.iter().enumerate().filter(|(_, s)| !s.hidden || p["includeHidden"] == true).collect();
    let durations: Vec<_> = slides
        .iter()
        .map(|(_, s)| {
            if p["useTimings"] != false {
                s.transition.as_ref().and_then(|t| t.advance_after_ms).map(|ms| ms as f64 / 1000.0).unwrap_or(seconds)
            } else {
                seconds
            }
        })
        .collect();
    let total: f64 = durations.iter().sum();
    if total <= 0.0 || total > 3600.0 {
        return Err("Giới hạn video 1 giờ; không có slide để xuất".into());
    }
    let mut encoder = encoder(path, width, height, fps, true)?;
    let started = Instant::now();
    let mut frame_no = 0u64;
    let result = (|| -> Result<(), String> {
        for ((index, slide), duration) in slides.iter().zip(durations) {
            let mut media = Vec::new();
            clips(&slide.shapes, &mut media);
            let mut sounds = Vec::new();
            for clip in media {
                if clip.video {
                    return Err("Xuất video có clip video nhúng chưa được hỗ trợ; dùng slide ảnh và âm thanh".into());
                }
                if !clip.autoplay || (clip.narration && (doc.show.without_narration || p["narration"] == false)) {
                    continue;
                }
                if clip.play_across_slides {
                    return Err("Âm thanh xuyên slide chưa hỗ trợ trong xuất MP4".into());
                }
                let item = doc.media.iter().find(|m| m.id == clip.media).ok_or("Thiếu tệp âm thanh")?;
                let pcm = deckcraft_media::audio::decode(&item.data).map_err(|e| format!("Không đọc được âm thanh: {e}"))?;
                sounds.push(Sound { pcm, clip });
            }
            let mut skip = Vec::new();
            hidden_speakers(&slide.shapes, &mut skip);
            let image = deckcraft_engine::render::render_slide(
                doc,
                *index,
                &deckcraft_engine::render::RenderOpts {
                    scale: width as f64 / doc.slide_size.width,
                    size: Some((width, height)),
                    skip: &skip,
                    ..Default::default()
                },
            );
            let stride = width as usize * 4;
            let mut bgra = Vec::with_capacity(image.pixels.len());
            for row in image.pixels.chunks_exact(stride).rev() {
                for px in row.as_chunks::<4>().0 {
                    let white = 255 - px[3];
                    bgra.extend_from_slice(&[px[2].saturating_add(white), px[1].saturating_add(white), px[0].saturating_add(white), 255]);
                }
            }
            let frames = (duration * fps as f64).ceil() as u64;
            for f in 0..frames {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Đã hủy xuất video".into());
                }
                encoder.send_frame_buffer(&bgra, (frame_no * 10_000_000 / fps as u64) as i64).map_err(|e| format!("Lỗi xử lý video: {e}"))?;
                let mut audio = Vec::with_capacity((48000 / fps * 4) as usize);
                for sample in (f * 48000 / fps as u64)..((f + 1) * 48000 / fps as u64) {
                    for ch in 0..2 {
                        let mut sum = 0.0f32;
                        for sound in &sounds {
                            let time = sample as f64 / 48000.0;
                            let start = sound.clip.trim_start_ms as f64 / 1000.0;
                            let end = if sound.clip.trim_end_ms > 0 { sound.clip.trim_end_ms as f64 / 1000.0 } else { sound.pcm.duration() };
                            let span = (end - start).max(0.0);
                            let t = if sound.clip.loop_play && span > 0.0 { time % span } else { time };
                            if t < span {
                                let fadein = sound.clip.fade_in_ms as f64 / 1000.0;
                                let fadeout = sound.clip.fade_out_ms as f64 / 1000.0;
                                let gain = if fadein > 0.0 { (t / fadein).min(1.0) } else { 1.0 }
                                    * if fadeout > 0.0 { ((span - t) / fadeout).min(1.0) } else { 1.0 };
                                sum += sound.pcm.at(((start + t) * sound.pcm.rate as f64) as usize, ch) * sound.clip.volume as f32 * gain as f32;
                            }
                        }
                        audio.extend_from_slice(&((sum.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
                    }
                }
                encoder.send_audio_buffer(&audio, (frame_no * 10_000_000 / fps as u64) as i64).map_err(|e| format!("Lỗi xử lý video: {e}"))?;
                frame_no += 1;
                if let Ok(mut p) = progress.lock() {
                    p["progress"] = json!((frame_no as f64 / fps as f64 / total).min(0.99));
                    p["message"] = json!("Đang xuất slide và âm thanh; hiệu ứng động chưa được dựng");
                }
                // Pace the upstream encoder's unbounded queue; cancellation checked every 20 ms.
                let due = Duration::from_secs_f64(frame_no as f64 / fps as f64);
                while started.elapsed() < due {
                    if cancel.load(Ordering::Relaxed) {
                        return Err("Đã hủy xuất video".into());
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
        Ok(())
    })();
    let finish = encoder.finish().map_err(|e| format!("Lỗi xử lý video: {e}"));
    result.and(finish)
}

use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
struct Screen {
    encoder: Option<VideoEncoder>,
    flags: ScreenFlags,
    started: Instant,
    last: Instant,
    last_frame: Vec<u8>,
}
struct ScreenFlags {
    path: PathBuf,
    cancel: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    width: u32,
    height: u32,
    source_width: u32,
    source_height: u32,
}
impl GraphicsCaptureApiHandler for Screen {
    type Flags = ScreenFlags;
    type Error = String;
    fn new(ctx: Context<ScreenFlags>) -> Result<Self, String> {
        let flags = ctx.flags;
        Ok(Self {
            encoder: Some(encoder(&flags.path, flags.width, flags.height, 15, false)?),
            flags,
            last_frame: Vec::new(),
            started: Instant::now(),
            last: Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now),
        })
    }
    fn on_frame_arrived(&mut self, frame: &mut Frame, control: InternalCaptureControl) -> Result<(), String> {
        if self.flags.cancel.load(Ordering::Relaxed) || self.flags.stop.load(Ordering::Relaxed) || self.started.elapsed() > Duration::from_secs(3600)
        {
            control.stop();
            return Ok(());
        }
        if self.last.elapsed() < Duration::from_millis(66) {
            return Ok(());
        }
        self.last = Instant::now();
        if frame.width() != self.flags.source_width || frame.height() != self.flags.source_height {
            return Err("Kích thước cửa sổ thay đổi; dừng quay".into());
        }
        let buffer = frame.buffer_crop(0, 0, self.flags.width, self.flags.height).map_err(|e| format!("Lỗi xử lý video: {e}"))?;
        let mut scratch = Vec::new();
        let raw = buffer.as_nopadding_buffer(&mut scratch);
        self.last_frame.clear();
        for row in raw.chunks_exact(self.flags.width as usize * 4).rev() {
            self.last_frame.extend_from_slice(row);
        }
        let timestamp = (self.started.elapsed().as_nanos() / 100).min(i64::MAX as u128) as i64;
        self.encoder.as_mut().ok_or("Encoder closed")?.send_frame_buffer(&self.last_frame, timestamp).map_err(|e| format!("Lỗi xử lý video: {e}"))
    }
    fn on_closed(&mut self) -> Result<(), String> {
        Ok(())
    }
}
fn record_screen(path: &Path, cancel: Arc<AtomicBool>, stop: Arc<AtomicBool>, progress: Arc<Mutex<Value>>) -> Result<(), String> {
    use windows_capture::settings::{
        ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings, MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
    };
    let item = windows_capture::graphics_capture_picker::GraphicsCapturePicker::pick_item()
        .map_err(|e| format!("Lỗi xử lý video: {e}"))?
        .ok_or("Đã hủy chọn màn hình")?;
    let (w, h) = item.size().map_err(|e| format!("Lỗi xử lý video: {e}"))?;
    if w < 2 || h < 2 || w > 3841 || h > 2161 {
        return Err("Vùng quay cần từ 2×2 đến 3840×2160".into());
    }
    let settings = Settings::new(
        item.retained_source(),
        CursorCaptureSettings::Default,
        DrawBorderSettings::Default,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        ScreenFlags {
            path: path.to_path_buf(),
            cancel: cancel.clone(),
            stop: stop.clone(),
            width: w as u32 / 2 * 2,
            height: h as u32 / 2 * 2,
            source_width: w as u32,
            source_height: h as u32,
        },
    );
    let capture = Screen::start_free_threaded(settings).map_err(|e| format!("Lỗi xử lý video: {e}"))?;
    let callback = capture.callback();
    let began = Instant::now();
    while !capture.is_finished() && !cancel.load(Ordering::Relaxed) && !stop.load(Ordering::Relaxed) && began.elapsed() < Duration::from_secs(3600) {
        if let Ok(mut p) = progress.lock() {
            p["message"] = json!(format!("Đang quay màn hình (không âm thanh): {} giây", began.elapsed().as_secs()));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    capture.stop().map_err(|e| format!("Lỗi xử lý video: {e}"))?;
    drop(item);
    let mut screen = callback.lock();
    let mut encoder = screen.encoder.take().ok_or("Encoder closed")?;
    if screen.last_frame.is_empty() {
        let _ = encoder.finish();
        return Err("Chưa nhận được khung hình; không lưu video rỗng".into());
    }
    encoder
        .send_frame_buffer(&screen.last_frame, (screen.started.elapsed().as_nanos() / 100).min(i64::MAX as u128) as i64)
        .map_err(|e| format!("Lỗi xử lý video: {e}"))?;
    encoder.finish().map_err(|e| format!("Lỗi xử lý video: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    #[test]
    fn native_mp4_has_video_and_audio_without_ffmpeg() {
        let _com = winsafe::CoInitializeEx(winsafe::co::COINIT::MULTITHREADED).unwrap();
        let dir = std::env::temp_dir().join(format!("vietslide-mp4-poc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("synthetic.mp4");
        let mut writer = encoder(&path, 320, 180, 10, true).unwrap();
        let pixels = vec![200u8; 320 * 180 * 4];
        for frame in 0..10 {
            writer.send_frame_buffer(&pixels, frame * 1_000_000).unwrap();
            writer.send_audio_buffer(&[0; 4800 * 2 * 2], frame * 1_000_000).unwrap();
        }
        writer.finish().unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.windows(4).any(|w| w == b"ftyp"));
        assert!(bytes.windows(4).any(|w| w == b"vide"));
        assert!(bytes.windows(4).any(|w| w == b"soun"));
        let bytes = Arc::new(bytes);
        let mut decoder = deckcraft_media::video::VideoDecoder::open(bytes.clone()).unwrap();
        assert_eq!(decoder.size(), (320, 180));
        assert!(decoder.next_frame().unwrap().is_some());
        assert!(deckcraft_media::audio::decode(&bytes).unwrap().frames() > 0);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn slide_export_encodes_color_audio_and_cancel_never_publishes_destination() {
        let _com = winsafe::CoInitializeEx(winsafe::co::COINIT::MULTITHREADED).unwrap();
        let mut session = deckcraft_engine::Session::with_new();
        session.execute("design.background", &json!({"color":"#E02020"})).unwrap();
        let tone: Vec<i16> = (0..48000).map(|i| ((i as f64 * std::f64::consts::TAU * 440.0 / 48000.0).sin() * 10000.0) as i16).collect();
        let audio = crate::recording::wav(&tone, 48000, 1).unwrap();
        session
            .execute(
                "insert.audio",
                &json!({"name":"test.wav","data":deckcraft_engine::cmd::base64_encode(&audio),"autoplay":true,"hide":true,"narration":true}),
            )
            .unwrap();
        let dir = std::env::temp_dir().join(format!("vietslide-export-proof-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("slides.mp4");
        let progress = Mutex::new(json!({}));
        export_slides(
            &session.doc().unwrap().doc,
            &path,
            VideoOptions { width: 320, fps: 10, seconds: 0.5 },
            &json!({}),
            &AtomicBool::new(false),
            &progress,
        )
        .unwrap();
        let bytes = Arc::new(std::fs::read(&path).unwrap());
        let pcm = deckcraft_media::audio::decode(&bytes).unwrap();
        assert!(pcm.rms() > 0.01);
        let mut decoder = deckcraft_media::video::VideoDecoder::open(bytes).unwrap();
        let frame = decoder.next_frame().unwrap().unwrap();
        assert_eq!((frame.width, frame.height), (320, 180));
        let mut backend = NativeVideo::default();
        let result = backend.start(session.doc().unwrap().doc.clone(), &json!({"path":path}));
        assert!(result.is_err());
        let before = std::fs::read(&path).unwrap();
        assert!(backend.start(session.doc().unwrap().doc.clone(), &json!({"path":path})).is_err());
        assert_eq!(before, std::fs::read(&path).unwrap());
        let cancelled = dir.join("cancelled.mp4");
        backend.start(session.doc().unwrap().doc.clone(), &json!({"path":cancelled,"width":320,"secondsPerSlide":0.5})).unwrap();
        backend.cancel();
        let deadline = Instant::now() + Duration::from_secs(15);
        while backend.status()["running"] == true && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_ne!(backend.status()["running"], true);
        assert!(!cancelled.exists());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
