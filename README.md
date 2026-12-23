# Lịch Vạn Niên – Android

Bản cập nhật 1.1: chừa khoảng trống phía trên cho camera đục lỗ, chuyển các nút điều hướng tháng xuống cuối nội dung và bổ sung launcher icon chữ LỊCH VN nền đen/chữ trắng.

## Build APK bằng GitHub Actions

1. Upload toàn bộ nội dung thư mục này lên thư mục gốc của GitHub repository (giữ nguyên thư mục `.github`).
2. Mở **Actions → Build APK → Run workflow**.
3. Khi workflow thành công, tải artifact `LichVanNien-apk-v1.1` và giải nén để lấy `app-release.apk`.

## Ký APK để cập nhật đè lên bản đã cài

Để Android cho phép cài bản 1.1 đè lên bản 1.0, mọi bản APK phải được ký bằng cùng một keystore. Workflow hỗ trợ 4 GitHub Actions Secrets:

- `ANDROID_KEYSTORE_BASE64`: nội dung file keystore đã mã hóa Base64.
- `ANDROID_KEYSTORE_PASSWORD`: mật khẩu keystore.
- `ANDROID_KEY_ALIAS`: alias của key.
- `ANDROID_KEY_PASSWORD`: mật khẩu key.

Thêm tại **Repository → Settings → Secrets and variables → Actions → New repository secret**. Không commit file `.jks` hoặc mật khẩu vào repository.

Nếu chưa cấu hình các Secrets trên, workflow vẫn build bằng debug key tạm thời; khi cài APK mới, Android có thể yêu cầu gỡ bản cũ trước.


## v1.2 updates
- User-configurable reminder time for lunar day 1 and/or day 15, persisted on-device.
- Upcoming reminder is rescheduled after notification and device reboot.
- Daily traditional hoang-dao hour reference and rotating reflective guidance for the default 26/07/1995 profile.
- Version code 3 / version name 1.2.

The astrology/numerology content is cultural reference and reflection, not a factual prediction.


## v1.2.1 – Rust build fix

- Fixed both Rust E0716 temporary-borrow errors in `rust/src/ui.rs`.
- Removed an unnecessary `mut` from the JNI reminder text function.
- Aligned `ANDROID_NDK_ROOT` with `ANDROID_NDK_HOME` in the GitHub Actions Rust build step.
