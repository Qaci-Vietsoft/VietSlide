# PoC Evidence — Media Codec & Playback Gate (Tasks 6.3 & 6.4)

## Candidate Codec / Demux / Audio Matrix (Task 6.3)

| Platform | Container | Video Codec | Candidate Decoder | Audio Codec | Candidate Audio/Demux | Support Claim | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Native (Windows) | WebM | AV1 | `rav1d` (Pure Rust candidate) | Opus / Vorbis | Demux/audio crate TBD (`matroska-demuxer` + `audiopus`/`symphonia` + `cpal`) | Not yet claimed | **UNVERIFIED** |
| Native (Windows) | MP4 / MOV | H.264 / HEVC | Optional `native-ffmpeg` feature (NOT pulled into WASM) | AAC | Optional `native-ffmpeg` | Not yet claimed | **UNVERIFIED** |
| Native / WASM | WebM | VP9 | **None selected** | Opus | N/A | **UNSUPPORTED** (must NOT be marked supported without a verified decoder) | **UNSUPPORTED** |
| WASM (Browser) | WebM / MP4 | AV1 / H.264 | Browser `<video>` / WebCodecs bridge (no FFmpeg in WASM) | Opus / AAC | Browser media pipeline | Not yet claimed | **UNVERIFIED** |

## Playback Lifecycle & A/V Sync Evidence (Task 6.4)
- Spec targets (`specs/platform-presentation/spec.md`):
  - Lifecycle: `play`, `pause`, `seek`, `volume`, segment `loop` (`start..end`), and clean audio/task teardown on exit.
  - A/V sync target: absolute timestamp drift `<= 80ms` on fixed clip fixture.
  - Unsupported codec inside a recognized container must report an explicit error without crashing.
- Current Status: **UNVERIFIED** (Tasks 6.3 and 6.4 remain open; no real media clip fixture decode/playback/A-V sync measurement has been executed yet).
