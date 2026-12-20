//! The MP4 export's timeline and audio mix. Trim, fade and volume follow the playback contract
//! ([`ClipParams`]), audio is band-limited to 48 kHz before mixing, and slides, frames and audio
//! share one clock, so rounding never accumulates.
use deckcraft_media::audio::Pcm;
use deckcraft_media::clip::ClipParams;

/// The export's audio rate.
pub(crate) const RATE: u32 = 48_000;

/// The frame each slide starts on, and the end frame last: the running total of the slide
/// durations, rounded to a frame. Each boundary is within half a frame of its true time, so the
/// whole video is too, however many short slides there are (BUG-1201). A slide shorter than half
/// a frame may get no frame of its own; as its audio stops at the next slide, as in playback, the
/// export loses at most that half frame of it.
pub(crate) fn boundaries(durations: &[f64], fps: u32) -> Vec<u64> {
    let mut out = Vec::with_capacity(durations.len() + 1);
    out.push(0);
    let mut elapsed = 0.0;
    for duration in durations {
        elapsed += if duration.is_finite() { duration.max(0.0) } else { 0.0 };
        out.push((elapsed * f64::from(fps.max(1))).round() as u64);
    }
    out
}

/// The first audio sample of `frame`: frames and audio count on the same clock.
pub(crate) fn frame_sample(frame: u64, fps: u32) -> u64 {
    frame * u64::from(RATE) / u64::from(fps.max(1))
}

/// One clip's audio, converted to the export rate, and how it plays.
pub(crate) struct Track {
    left: Vec<f32>,
    right: Vec<f32>,
    params: ClipParams,
    /// The source's length in seconds, the duration [`ClipParams`] ranges and fades are of.
    duration: f64,
    looped: bool,
}

impl Track {
    /// `pcm` resampled with a windowed-sinc low-pass to 48 kHz (BUG-1202). Mono plays on both
    /// sides; past two channels, the first two play, as in slide playback.
    pub(crate) fn new(pcm: &Pcm, params: ClipParams, looped: bool) -> Result<Track, String> {
        let channels = usize::from(pcm.channels.max(1)).min(2);
        let frames = pcm.frames();
        let planar: Vec<Vec<f32>> = (0..channels).map(|c| (0..frames).map(|f| pcm.at(f, c)).collect()).collect();
        let inputs: Vec<&[f32]> = planar.iter().map(Vec::as_slice).collect();
        let mut out =
            craft_audio_dsp::offline::resample(&inputs, pcm.rate, RATE).ok_or_else(|| format!("Unsupported sample rate: {} Hz", pcm.rate))?;
        let left = if out.is_empty() { Vec::new() } else { out.remove(0) };
        let right = if out.is_empty() { left.clone() } else { out.remove(0) };
        Ok(Track { left, right, params, duration: pcm.duration(), looped })
    }

    /// The stereo sample `n` samples after the slide starts: media time is the trimmed start plus
    /// the time played, wrapped in the played range when looping; gain is [`ClipParams::gain`],
    /// so trims (BUG-1199) and fades (BUG-1200) match playback.
    pub(crate) fn sample(&self, n: u64) -> [f32; 2] {
        let (start, end) = self.params.range(self.duration);
        let span = end - start;
        if !(span.is_finite() && span > 0.0) {
            return [0.0; 2];
        }
        let played = n as f64 / f64::from(RATE);
        let t = if self.looped {
            start + played % span
        } else if played < span {
            start + played
        } else {
            return [0.0; 2];
        };
        let gain = self.params.gain(t, self.duration);
        if gain <= 0.0 {
            return [0.0; 2];
        }
        // The sample at or before t, as playback reads, never past the last one before the end.
        let last = ((end * f64::from(RATE)).ceil() as usize).saturating_sub(1);
        let i = ((t * f64::from(RATE) + 1e-6).floor() as usize).min(last);
        [self.left.get(i).copied().unwrap_or(0.0) * gain, self.right.get(i).copied().unwrap_or(0.0) * gain]
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn tone(rate: u32, channels: u16, seconds: f64, hz: f64) -> Pcm {
        let frames = (seconds * f64::from(rate)).round() as usize;
        let samples = (0..frames)
            .flat_map(|f| {
                let v = (2.0 * std::f64::consts::PI * hz * f as f64 / f64::from(rate)).sin() as f32 * 0.5;
                std::iter::repeat_n(v, usize::from(channels))
            })
            .collect();
        Pcm { rate, channels, samples }
    }

    /// The samples a track plays from the start of its slide until it falls silent for good.
    fn played(track: &Track, max_seconds: f64) -> Vec<[f32; 2]> {
        (0..(max_seconds * f64::from(RATE)) as u64).map(|n| track.sample(n)).collect()
    }

    fn audible_seconds(samples: &[[f32; 2]]) -> f64 {
        samples.iter().rposition(|s| s[0].abs() > 1e-4).map_or(0.0, |i| (i + 1) as f64 / f64::from(RATE))
    }

    /// BUG-1199: trimEnd is cut off the tail, as in playback: 10 s, trim 1 s / 2 s plays 7 s.
    #[test]
    fn trim_end_is_cut_from_the_tail_like_playback() {
        let pcm = tone(RATE, 1, 10.0, 440.0);
        let params = ClipParams::from_ms(1000, 2000, 0, 0, 1.0);
        assert_eq!(params.range(pcm.duration()), (1.0, 8.0));
        let track = Track::new(&pcm, params, false).unwrap();
        let seconds = audible_seconds(&played(&track, 10.0));
        assert!((seconds - 7.0).abs() < 0.01, "plays {seconds} s, playback plays 7 s");
        // No tail trim plays to the end; a trim that would leave nothing plays the whole clip, as playback does.
        let whole = Track::new(&pcm, ClipParams::from_ms(1000, 0, 0, 0, 1.0), false).unwrap();
        assert!((audible_seconds(&played(&whole, 10.0)) - 9.0).abs() < 0.01);
        let invalid = Track::new(&pcm, ClipParams::from_ms(6000, 6000, 0, 0, 1.0), false).unwrap();
        assert!((audible_seconds(&played(&invalid, 11.0)) - 10.0).abs() < 0.01);
    }

    /// The tail trim is a hard edge: nothing after the trimmed end is ever read, even on the
    /// last sample before it.
    #[test]
    fn the_tail_trim_never_reads_past_the_end() {
        let rate = RATE as usize;
        let mut samples = vec![0.0; rate];
        samples.extend(std::iter::repeat_n(1.0, rate));
        let pcm = Pcm { rate: RATE, channels: 1, samples };
        let track = Track::new(&pcm, ClipParams::from_ms(0, 1000, 0, 0, 1.0), false).unwrap();
        let loud = played(&track, 2.0).iter().position(|s| s[0].abs() > 0.01);
        assert_eq!(loud, None, "audio from after the trimmed end was played");
    }

    /// BUG-1200: the export's gain is ClipParams::gain at the same media time, for no fade, short
    /// and over-long fades, trims and loops.
    #[test]
    fn fades_match_the_playback_gain() {
        let pcm = Pcm { rate: RATE, channels: 1, samples: vec![0.5; 2 * RATE as usize] };
        for (params, looped) in [
            (ClipParams::from_ms(0, 0, 0, 0, 1.0), false),
            (ClipParams::from_ms(0, 0, 300, 200, 0.8), false),
            (ClipParams::from_ms(0, 0, 10_000, 10_000, 1.0), false),
            (ClipParams::from_ms(200, 300, 400, 400, 1.0), true),
        ] {
            let track = Track::new(&pcm, params, looped).unwrap();
            let (start, end) = params.range(pcm.duration());
            for n in (0..3 * RATE as u64).step_by(997) {
                let played = n as f64 / f64::from(RATE);
                let t = if looped { start + played % (end - start) } else { start + played };
                let expected = if t < end { 0.5 * params.gain(t, pcm.duration()) } else { 0.0 };
                let got = track.sample(n)[0];
                assert!((got - expected).abs() < 2e-3, "{params:?} at {played:.3}s: {got} vs playback {expected}");
            }
        }
        // The report's case: a 2 s clip with 10 s fades is at full volume in the middle.
        let long = Track::new(&pcm, ClipParams::from_ms(0, 0, 10_000, 10_000, 1.0), false).unwrap();
        assert!((long.sample(u64::from(RATE)).iter().copied().fold(0.0, f32::max) - 0.5).abs() < 2e-3);
    }

    /// BUG-1201: 100 slides of 101 ms at 10 fps make about 10.1 s, not 20 s, and every boundary
    /// stays within half a frame of its time.
    #[test]
    fn short_slides_do_not_add_up_rounding() {
        let durations = vec![0.101; 100];
        let fps = 10;
        let bounds = boundaries(&durations, fps);
        let total = *bounds.last().unwrap() as f64 / f64::from(fps);
        assert!((total - 10.1).abs() <= 0.5 / f64::from(fps), "the video lasts {total} s");
        let mut elapsed = 0.0;
        for (k, d) in durations.iter().enumerate() {
            elapsed += d;
            let at = bounds[k + 1] as f64 / f64::from(fps);
            assert!((at - elapsed).abs() <= 0.5 / f64::from(fps) + 1e-9, "slide {k} ends at {at} s, not {elapsed} s");
        }
        // Audio follows the same clock: the sample at a boundary is that frame's first sample.
        assert_eq!(frame_sample(bounds[50], fps), bounds[50] * u64::from(RATE) / u64::from(fps));
        assert!(bounds.windows(2).all(|w| w[0] <= w[1]));
    }

    /// BUG-1202: a 40 kHz tone in a 96 kHz source is above the export's Nyquist frequency and is
    /// removed, not folded down to 8 kHz; an in-band tone passes, from every common source rate.
    #[test]
    fn resampling_removes_out_of_band_audio_and_keeps_the_passband() {
        let rms = |s: &[[f32; 2]], ch: usize| (s.iter().map(|v| v[ch] * v[ch]).sum::<f32>() / s.len() as f32).sqrt();
        let middle = |track: &Track| played(track, 1.0)[4800..43200].to_vec();
        let alias = Track::new(&tone(96_000, 1, 1.0, 40_000.0), ClipParams::default(), false).unwrap();
        let level = rms(&middle(&alias), 0);
        assert!(level < 0.005, "the 40 kHz tone comes through at RMS {level}");
        for rate in [16_000, 44_100, 48_000, 96_000] {
            let pass = Track::new(&tone(rate, 2, 1.0, 1_000.0), ClipParams::default(), false).unwrap();
            let s = middle(&pass);
            for ch in 0..2 {
                let level = rms(&s, ch);
                assert!((level - 0.5 / 2f32.sqrt()).abs() < 0.01, "{rate} Hz channel {ch}: RMS {level}");
            }
        }
    }
}
