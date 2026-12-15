# Media commands — native VietSlide Windows host

This describes app commands. The headless engine/CLI does not install native microphone/video adapters. A confined agent cannot start, pause/commit/recover microphone audio or run native video/capture jobs. Tests use synthetic media and never open a microphone.

## Narration

- `app.narration.devices {}` → indexed names; `app.narration.refresh {}` refreshes the device inventory.
- `app.narration.start {consent:true,device?:index,multiSlide?:bool}` → opens the explicitly chosen/default mic. `multiSlide` defaults false for compatibility.
- `app.narration.status {}` → `recording`, `available` (adapter present, not device readiness), `info:{paused,level,seconds,draft}`.
- `app.narration.pause {paused:bool}` excludes paused input from the WAV and timing.
- `app.narration.stop {}` stops and inserts completed WAV audio as autoplay, hidden narration. Multi-slide mode also stores its duration in slide advance timing. One Undo per committed segment.
- Pause remains active across slide boundaries; the native adapter sets the pause flag before opening the next stream.
- In multi-slide mode, changing editor slide commits the old segment by stable document UID/SlideId, restores selection, and starts the new segment. Switching documents or deleting the target preserves unfinished native data instead of inserting on a wrong slide. Segments already inserted remain until Undo.
- `app.narration.cancel {}` discards only the current recording.
- `app.narration.drafts {}` lists recoverable files in the profile; `app.narration.recover {id}` repairs and inserts the chosen owned draft on the currently selected slide. Path traversal/symlinks are rejected. A draft is removed after a successful commit; failed commits retain it.
- Capture uses a bounded 16-chunk callback queue and incremental PCM WAV files, with periodic disk sync. Per-segment cap: 128 MB; committing/playback still needs RAM. Not an unlimited streaming document store.
- `insert.audio` adds optional `narration:bool` and `timing:bool` alongside `autoplay`/`hide`. Timing is derived from probed audio duration and applies atomically with insertion. PPTX uses `p:audio isNarration="1"`; show settings without narration skip these tracks.

## Native video jobs

- `file.exportVideo {path,width?:320..1920,fps?:1..30,secondsPerSlide?:0.1..600,useTimings?:bool,narration?:bool,includeHidden?:bool}` → `{started:true,screen:false}`. Width must be even; defaults 1280/10 fps/5 seconds. Uses embedded autoplay audio and slide narration. An external `audio` path is explicitly rejected: insert it in a slide first. Whole export cap: one hour.
- `app.screen.start {consent:true,path?}` → `{started:true,screen:true}`; opens the Windows capture picker. No actual capture starts until the user selects a source. Recording is silent; default capture border/cursor behavior remains controlled by Windows. Source cap approximately 3840×2160; an odd right/bottom edge is cropped by one pixel. Resizing a captured window fails explicitly.
- If `path` is omitted, the native Save dialog asks for a new `.mp4` name. An existing destination is rejected. Encoding happens to an owned temporary sibling; publication uses a no-overwrite hard link after successful finalization. Non-NTFS filesystems without hard links can fail publication explicitly.
- `app.video.status {}` → `available`, `running`, `screen` while active, `progress`; when finished: `success`, `path`, `message`. Starting is not the same as completing an export.
- `app.video.cancel {}` requests cancellation; poll until `running:false`. No destination is published on cancellation.
- `app.video.stop {}` finishes a screen capture. It is not cancellation and does not stop an ordinary slide export.
- Progress/cancel/stop are accessible under the Record tab. A completed job announces a status message even after changing tabs.
- MP4 encoding uses Windows H.264/AAC, no FFmpeg. Audio is mixed to 48 kHz stereo PCM before AAC encoding. The locally patched MIT encoder has bounded frame/audio queues (3/8).

## Explicit limits

- Export renders static slide frames; animation/transition rendering is not implemented in this MP4 path.
- Embedded video and audio crossing slide boundaries return unsupported errors; they are not silently omitted.
- Screen capture does not mux microphone/system audio.
- Narration follows editor slide selection, not the independently running Presenter window.
- Real devices, OS capture permission/picker, system-specific codec availability and screen capture require manual/hardware acceptance in addition to unit tests.
