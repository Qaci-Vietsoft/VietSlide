# VietSlide independent acceptance audit v2 - 14 December 2026

These are **external QA tools**, not application runtime dependencies. They modify only synthetic presentations in the separately launched audit instance. No provider credential is used.

## Run

From `D:/VietSlide`, with Python 3.11, Pillow, pypdf and reportlab available:

```powershell
python -X utf8 tools/spec_audit_20261214/client.py
python -X utf8 tools/spec_audit_20261214/run_tests.py
python -X utf8 tools/spec_audit_20261214/extended_tests.py
python -X utf8 tools/spec_audit_20261214/security_tests.py
python -X utf8 tools/spec_audit_20261214/fresh_checks.py
python -X utf8 tools/spec_audit_20261214/build_report.py
python -X utf8 tools/spec_audit_20261214/validate_report.py
```

`run_tests.py` and `extended_tests.py` accept case IDs to rerun only selected cases. The security suite is intentionally small and runs its three cases together. Keep the test instance alive until all native tests finish. To close **that instance only**:

```powershell
python -X utf8 -c "import sys;sys.path.insert(0,'tools/spec_audit_20261214');from client import call;call('app.quit',{'save':False})"
```

Existing source suites were executed separately from `deckcraft-base`, using `CARGO_TARGET_DIR=D:/VietSlide/build/deckcraft`, `--offline --locked`, and `cargo test -p deckcraft-engine --lib` / `cargo test -p deckcraft-ui-egui --lib`. Those suites do not prove distribution-binary/source equivalence. Do not substitute the older CLI executable for the native audit binary.

## Evidence

- Submission PDF: `output/pdf/VietSlide-Bao-cao-kiem-chung-2026-12-14-v2.pdf`.
- Fresh results, assertions, command traces and CSV: `reports/spec-audit-2026-12-14-v2/`.
- V1 is preserved separately and used only for numerical before/after comparisons. No prior failure verdict is the basis of a current result.
- Startup verifies EXE SHA-256 and three bundled dictionary files. The same run directory cannot be relaunched over its existing session; choose a fresh directory for a later independent audit.
- `fresh_checks.py` leaves A06 pending until its three new screenshots are visually reviewed. Record the observed visual evidence before building the final report; do not automatically call it PASS based on code alone.
- Every successful screenshot has a matching accessibility tree and UI state.
- Requirements include all 88 headings from 21 current spec files; legacy phase-0 and archives are excluded explicitly.
- `report_status` distinguishes capture/OS limitations from failed product assertions while retaining the original test `status` and error.
- Initial run logs are retained, including harness setup corrections (notes opt-in, ambiguous tab labels and asynchronous resize). The latest per-case JSON and consolidated `test-results.json` are authoritative for final results; the corresponding retest logs remain available.
- Never count a successful unsupported-feature rejection as successful implementation of that feature.
- Do not distribute `private/`: it contains the disposable profile and local control token. It contains no provider API key, but is still private session data.

## Audit boundaries

Fixtures are original synthetic data created by these scripts. Most content setup uses real registered commands; tab selection and AI settings also use native UI clicks. This is not full mouse-only E2E coverage, a screenshot baseline comparison, real-provider AI acceptance, an audio/codec/device certification, or complete PowerPoint compatibility testing.

Product defects found by this audit are reported, not silently fixed. Existing uncommitted product changes are preserved. Empty title/body placeholders are removed only from synthetic object-insertion fixtures, so image/table/chart screenshots are unobstructed; localization/layout tests deliberately retain them.
