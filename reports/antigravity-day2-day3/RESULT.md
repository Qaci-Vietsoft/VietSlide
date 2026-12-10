# VietSlide — latest Day 2 & Day 3 automation run

Generated from the same cases.json as this run. BLOCKED is not PASS.

GUI SHA256: `48ED1918D1508A6B76DBD15CF6F42B60BCE18D5C1CB9B4388B74CCF5BF5B8B9C`
CLI SHA256: `158746B24F0609069D2BF306392C8D952BD521C3D54B7743157FB3E7B83FDFB2`
Platform: Windows 11

| Group | PASS | FAIL | BLOCKED |
|---|---:|---:|---:|
| All | 20 | 0 | 7 |
| D2- | 7 | 0 | 3 |
| D3- | 13 | 0 | 4 |

## Cases requiring attention

- D2-03 **BLOCKED**: Commands & save succeeded; audible playback requires physical speaker (BLOCKED for audio listening, PASS for command/persistence)
- D2-08 **BLOCKED**: Single-screen Presenter View PASS (captured); dual-monitor hardware test BLOCKED
- D2-09 **BLOCKED**: vi-VN dictionary available=False, folders=['D:\\VietSlide\\reports\\antigravity-day2-day3\\qa-profile\\AppData\\Roaming\\DeckCraft\\Dictionaries'], spelling issues=0
- D3-02 **BLOCKED**: Guidance UI verified (screenshot captured); physical microphone dictation BLOCKED
- D3-09 **BLOCKED**: Loopback GET=200, POST_in_show=303, POST_out_show=409; physical Wi-Fi phone test BLOCKED
- D3-16 **BLOCKED**: Exact consent rejection verified; real Gemini BLOCKED: no environment key
- D3-17 **BLOCKED**: Dark/Light captured; complete keyboard and DPI 150/200% qualification remains BLOCKED

## Evidence and limits

- cases.json / cases.csv / logs/qa-runner.log describe this run only.
- GUI images have accompanying accessibility trees; captures alone do not certify keyboard or all DPI settings.
- Missing Vietnamese dictionaries block offline spelling qualification.
- Real Gemini requires GEMINI_API_KEY and an actual nonempty provider draft; no key means BLOCKED.
- Hardware microphone, a second physical screen and a real Wi-Fi phone require separate qualification.
- logs/rust-tests.log is the earlier full regression run (1195 PASS, 2 known font FAIL, 2 ignored), not a claim that the full suite was rerun now.
- Latest source fix validation is in ../fix-final-2026-12-09/; the two missing-glyph baseline failures are not hidden or ignored.
