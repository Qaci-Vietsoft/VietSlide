# Local patches to windows-capture 2.0.1 (MIT)

Original: https://crates.io/crates/windows-capture/2.0.1 and https://github.com/NiiightmareXD/windows-capture.
Original license: LICENCE. Copyright and notices are unchanged.

- src/encoder.rs: initialize compressed media types through Windows H264/AAC factories; set rate and pixel aspect on uncompressed source descriptors; software encoding; bounded video/audio queues (3/8).
- src/settings.rs, src/graphics_capture_picker.rs, src/graphics_capture_api.rs: RetainedCaptureItem clones the agile WinRT graphics item for the capture worker while the original PickedGraphicsCaptureItem and its HWND/WinRT guard remain on the caller thread. The application retains the picker object until capture stops. No unsafe Send implementation is added.

The app owns consent, destination protection, progress, cancellation and recording limits. Changes are local; no upstream publication is implied.
