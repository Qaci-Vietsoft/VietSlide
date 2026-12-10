## ADDED Requirements

### Requirement: Presentation Day 2 controls
VietSlide SHALL expose transition/timing/sound/auto-advance, animation ordering/triggers, custom shows, presenter view, hidden slides and themes through the existing engine and UI command surfaces.

#### Scenario: Hidden slide navigation
- **WHEN** a user hides a slide and starts the normal show
- **THEN** normal navigation skips it and the saved file retains its hidden state

### Requirement: Explicit AI drafts
VietSlide SHALL use Ollama by default, permit an explicitly configured OpenAI-compatible API, and SHALL NOT change document content when generation finishes until the user applies a reviewed draft.

#### Scenario: Unavailable provider
- **WHEN** the configured provider cannot be reached
- **THEN** a readable error is shown and the document is unchanged

#### Scenario: Stale draft
- **WHEN** the document revision or current slide changes while generating
- **THEN** applying the draft is refused without changing the document

#### Scenario: External consent
- **WHEN** an external endpoint is configured without explicit consent or without HTTPS
- **THEN** the request is rejected before sending content

### Requirement: Report text import
VietSlide SHALL extract main text from DOCX and UTF-8 TXT/MD within automation file permissions and bounded resource limits, and SHALL show the extracted text before an AI request.

#### Scenario: Imported DOCX
- **WHEN** a valid DOCX is selected in the assistant
- **THEN** extracted main text populates a reviewable outline, without reading external relationships or importing Word layout

### Requirement: Embedding permitted fonts
VietSlide SHALL embed only supported standalone font faces permitting editable/installable outline embedding and SHALL report skipped families/styles and reasons.

#### Scenario: Restricted font
- **WHEN** a font has restricted, preview-only, bitmap-only or unknown rights
- **THEN** its bytes are not newly embedded and the report explains the skip

### Requirement: Phone control in LAN
VietSlide SHALL start phone control only on explicit request, with a fresh capability token, a QR link and a limited action surface.

#### Scenario: Invalid token
- **WHEN** a request lacks the current session token
- **THEN** it cannot read speaker notes or enqueue navigation

#### Scenario: Session stopped
- **WHEN** the user stops phone control or closes its panel
- **THEN** the listener is stopped and the pairing link is not reused for a new session

### Requirement: System dictation boundary
VietSlide SHALL explain how to enter text using operating-system dictation and SHALL NOT claim it bundles an independent speech recognition engine.

#### Scenario: OS dictation input
- **WHEN** the user focuses a text or notes editor and activates supported system dictation
- **THEN** recognized text enters the focused editor through the ordinary text input path

### Requirement: Complete and bounded phone HTTP requests
The phone server SHALL consume a complete Content-Length request body before enqueuing a command, with at most 8 KiB of headers, 64 KiB of body and a two-second read deadline. Ambiguous framing and unsupported transfer encodings SHALL be rejected without navigation.

#### Scenario: Fragmented form submission
- **WHEN** a valid POST body arrives over multiple TCP reads
- **THEN** the response is complete and the server half-closes gracefully without resetting the client connection

#### Scenario: Incomplete or ambiguous request
- **WHEN** the body is incomplete, Content-Length is repeated, or Transfer-Encoding is supplied
- **THEN** the server reports an HTTP error and does not enqueue navigation

### Requirement: QA evidence represents actual execution
The automation runner SHALL use valid provider configuration, distinguish consent rejection from unrelated errors, and SHALL NOT report real-provider PASS based only on the existence of a key. Summary counts SHALL be generated from the same case records as JSON and CSV.

#### Scenario: API key without a provider draft
- **WHEN** a key exists but no successful generation returns a nonempty draft
- **THEN** the real-provider case is not PASS
