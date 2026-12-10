# Báo cáo PoC Lưu An Toàn & Fault-Injection — Phase 0 (`phase-0-editor-foundation`)

> **Trạng thái Task 5.6:** **OPEN (`PASS` trên Windows 11 NTFS; `UNVERIFIED` trên macOS APFS và Linux ext4/btrfs)**.  
> Giao thức Atomic Save theo OS và toàn bộ bộ test fault-injection + khóa file thực tế đã chạy đạt trên Windows 11 NTFS (`crates/pptx/src/atomic_save.rs`). Do chưa có máy macOS/Linux thực tế trong phiên kiểm thử này, các nền tảng ngoài Windows được ghi rõ là `UNVERIFIED` và Task 5.6 vẫn giữ mở theo spec.

---

## 1. Giao thức Atomic Save (`crates/pptx/src/atomic_save.rs`)

1. **Serialize theo đích (`SaveCoordinator`):** Khóa mutex riêng theo đường dẫn đích đã chuẩn hóa để các lệnh lưu đồng thời vào cùng một file không race khi replace.
2. **File tạm duy nhất cùng thư mục đích:** Tạo bằng `OpenOptions::create_new(true)` (`.vietslide.<file>.<pid>.<seq>.tmp`) trong đúng thư mục đích (cùng volume/filesystem).
3. **Ghi hoàn chỉnh & đồng bộ:** Ghi toàn bộ ZIP payload -> `flush()` -> `sync_all()` -> đóng handle trước khi replace (bắt buộc trên Windows).
   - Mọi lỗi trước khi hoàn tất `sync_all()` đều xóa file tạm dở dang và trả `recovery_temp_path() == None` (file tạm không hoàn chỉnh **không bao giờ** được công bố là bản phục hồi hợp lệ).
4. **Thay thế nguyên tử theo OS:**
   - **Windows:** Win32 `MoveFileExW(temp, target, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`.
   - **Unix (macOS/Linux):** `std::fs::rename(temp, target)` + best-effort `sync_all()` thư mục cha.
   - Nếu replace thất bại (ví dụ file đích bị khóa), bản gốc giữ nguyên và file tạm đã hoàn chỉnh/sync được **giữ lại** qua `AtomicSaveError::ReplaceFailed { recovery_temp: Some(path), .. }`.
5. **Revision & Dirty Flag (`RevisionSaveTracker`):** Hoàn tất lưu snapshot revision `R` chỉ cập nhật `saved_revision = Some(R)` khi `R > prev` và `R <= revision`; chỉnh sửa mới tạo revision `R + 1` trong lúc đang lưu `R` **không** bị xóa cờ `is_dirty()`.

---

## 2. Ma trận Fault-Injection theo nền tảng & Filesystem

**Môi trường đã chạy:** Windows 11 Home Single Language 24H2 (`10.0.26100.9711`), NTFS, `cargo test -p pptx --locked`.

| Kịch bản kiểm thử | Test case (`crates/pptx`) | Windows 11 (NTFS) | macOS (APFS) | Linux (ext4 / btrfs) |
|---|---|---|---|---|
| Lỗi trước khi tạo file tạm (`BeforeCreateTemp`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, `recovery_temp=None`) | `UNVERIFIED` | `UNVERIFIED` |
| Giả lập hết dung lượng giữa chừng (`DuringWrite` / `StorageFull`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, file tạm dở bị xóa, `recovery_temp=None`) | `UNVERIFIED` | `UNVERIFIED` |
| Lỗi sau ghi trước finalize (`AfterWriteBeforeFinalize`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, file tạm dở bị xóa, `recovery_temp=None`) | `UNVERIFIED` | `UNVERIFIED` |
| Lỗi trước `sync_all()` (`BeforeSync`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, file tạm dở bị xóa, `recovery_temp=None`) | `UNVERIFIED` | `UNVERIFIED` |
| Lỗi sau `sync_all()` trước replace (`AfterSyncBeforeReplace`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, file tạm hoàn chỉnh được giữ và mở được) | `UNVERIFIED` | `UNVERIFIED` |
| Lỗi khi replace (`DuringReplace`) | `t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly` | **PASS** (bản gốc nguyên vẹn, file tạm hoàn chỉnh được giữ và mở được) | `UNVERIFIED` | `UNVERIFIED` |
| File đích bị khóa độc quyền bởi OS (`share_mode(0)`) | `t5_4_windows_ntfs_locked_target_preserves_original_and_recovery_temp` | **PASS** (`MoveFileExW` báo lỗi, bản gốc nguyên vẹn, temp hoàn chỉnh mở được) | `UNVERIFIED` | `UNVERIFIED` |
| Lưu đồng thời 8 luồng vào cùng một file đích | `t5_4_per_target_save_serialization_handles_concurrent_saves` | **PASS** (tuần tự hóa không hỏng ZIP) | `UNVERIFIED` | `UNVERIFIED` |
| Chỉnh sửa revision mới trong lúc lưu snapshot cũ | `t5_4_editing_newer_revision_while_saving_older_snapshot_keeps_dirty_flag` | **PASS** (`saved_revision=Some(1)`, `revision=2`, `is_dirty()==true`) | `UNVERIFIED` | `UNVERIFIED` |

---

## 3. Giới hạn & tuyên bố trung thực

- Kiểm thử hiện tại xác minh tính nguyên tử cấp hệ điều hành và bảo toàn bản gốc trên **Windows 11 NTFS** với fault-injection + khóa handle thực tế.
- Không cam kết chống mất điện đột ngột trên mọi loại ổ đĩa/filesystem (ví dụ write-back cache phần cứng tắt barrier); không tuyên bố đạt trên macOS/Linux khi chưa chạy trực tiếp trên các môi trường đó.
