pub mod lunar;
mod ui;

use jni::{objects::JClass, sys::{jlong, jstring}, JNIEnv};

// --- JNI: Kotlin gọi sang Rust để tính ngày báo kế tiếp và nội dung thông báo ---
#[no_mangle]
pub extern "system" fn Java_vn_lichvn_Native_nextReminder(_e: JNIEnv, _c: JClass, from_ms: jlong, hour: jni::sys::jint, minute: jni::sys::jint, new_moon: jni::sys::jboolean, full_moon: jni::sys::jboolean) -> jlong {
    lunar::next_reminder(from_ms, hour, minute, new_moon != 0, full_moon != 0)
}

#[no_mangle]
pub extern "system" fn Java_vn_lichvn_Native_reminderText(mut e: JNIEnv, _c: JClass, at_ms: jlong) -> jstring {
    e.new_string(lunar::reminder_text(at_ms)).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

// --- Điểm vào NativeActivity ---
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let _ = eframe::run_native("Lịch Vạn Niên", options, Box::new(|cc| Ok(Box::new(ui::CalApp::new(cc)))));
}
