# Provider evidence for the upcoming design adapter

Checked 2026-12-13. This records documentation, not successful API/vision testing.
No provider requests using a user key have been made for this change yet.

The existing VietSlide Gemini preset is `gemini-3.1-flash-lite`. Google's model page
lists text/image inputs and text output, so this ID is a candidate for the explicit
Gemini vision capability allowlist. It does not generate slide images itself.
[Official model documentation](https://aistudio.google.com/docs/models/gemini-3.1-flash-lite).

The image-understanding guide documents inline image data and uploaded image inputs.
The planned adapter will use bounded inline images with explicit consent; it will not
upload files or give the provider local paths. Wire format must be checked against the
specific API used by the existing transport before implementation.
[Official image input guide](https://aistudio.google.com/docs/image-understanding).

The user authorized at most 12 Gemini calls total: up to 3 for the vision PoC and up to
9 for three acceptance decks. Fresh local `GEMINI_API_KEY` setup is still pending.
Do not reuse the historical exposed key, silently change model/provider, or claim real
vision results based on these documentation links or fake-provider tests.
