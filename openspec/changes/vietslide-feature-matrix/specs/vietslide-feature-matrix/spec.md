# VietSlide Feature Matrix Specification

## ADDED Requirements

### Requirement: Microsoft/Google vs. VietSlide Column Separation
The product specification SHALL maintain an explicit mapping between **Tính năng ở Microsoft / Google** (reference capabilities) and **VietSlide** (actual product scope), together with implementation code (`Mã`: `C`, `M`, `C + M`, `C + V`, `C?`, `Không`) and release wave (`Đợt`: `MVP`, `Beta`, `GA`, `—`), as enumerated in `design.md` (rows 4–43).

#### Scenario: Reference vs. VietSlide scope lookup
- **WHEN** a contributor or QA engineer reviews any row from 4 to 43
- **THEN** both the Microsoft/Google reference column and the VietSlide scope column are explicitly defined alongside its `Mã` and `Đợt`.

### Requirement: Excluded Features Boundary (Rows 17 & 29)
The system SHALL NOT claim support or ship placeholder controls for features marked `Không` in the matrix: Icons, 3D Models, Stock images, Cameo (row 17) and Present Online, Live Subtitles, Audience Q&A (row 29).

#### Scenario: Auditing excluded rows
- **WHEN** QA verifies rows 17 and 29
- **THEN** both rows remain marked out-of-scope (`Không`) with no stub buttons.

### Requirement: Release Wave Gating (MVP, Beta, GA)
The system SHALL gate completion reporting by release wave (`MVP`, `Beta`, `GA`) so GA-only rows (rows 6, 21, 22-ink-edit, 28-record, 35, 42, 43-realtime) are never reported as completed MVP or Beta features.

#### Scenario: Evaluating MVP/Beta readiness
- **WHEN** a release readiness check runs for MVP or Beta
- **THEN** only rows belonging to that wave are required to pass, while GA rows remain explicitly deferred.
