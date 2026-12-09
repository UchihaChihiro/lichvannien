plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "vn.lichvn"
    compileSdk = 35
    defaultConfig {
        applicationId = "vn.lichvn"
        minSdk = 26
        targetSdk = 34 // giữ 34 để thanh hệ thống không đè lên giao diện (edge-to-edge bắt buộc từ 35)
        versionCode = 1
        versionName = "1.0"
        ndk { abiFilters += "arm64-v8a" }
    }
    buildTypes {
        release { signingConfig = signingConfigs.getByName("debug") } // ký tạm để cài trực tiếp
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}
