plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}
val releaseKeystorePath = System.getenv("ANDROID_KEYSTORE_PATH")
val releaseKeystorePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
val releaseKeyAlias = System.getenv("ANDROID_KEY_ALIAS")
val releaseKeyPassword = System.getenv("ANDROID_KEY_PASSWORD")

android {
    namespace = "vn.lichvn"
    compileSdk = 35
    defaultConfig {
        applicationId = "vn.lichvn"
        minSdk = 26
        targetSdk = 34 // giữ 34 để thanh hệ thống không đè lên giao diện (edge-to-edge bắt buộc từ 35)
        versionCode = 3
        versionName = "1.2"
        ndk { abiFilters += "arm64-v8a" }
    }
    signingConfigs {
        create("release") {
            if (!releaseKeystorePath.isNullOrBlank()) {
                storeFile = file(releaseKeystorePath)
                storePassword = releaseKeystorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }
    buildTypes {
        release {
            // Dùng khóa cố định từ GitHub Secrets để cài bản mới đè lên bản cũ.
            // Nếu chưa cấu hình Secrets, tạm dùng debug key (cần gỡ bản cũ trước khi cài).
            signingConfig = if (!releaseKeystorePath.isNullOrBlank()) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}
