package vn.lichvn

import android.Manifest
import android.app.NativeActivity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.provider.Settings

class MainActivity : NativeActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
        Reminder.schedule(this)
    }

    fun getReminderConfig(): String {
        val p = getSharedPreferences("reminder", MODE_PRIVATE)
        return "${p.getInt("hour", 7)},${p.getInt("minute", 0)},${p.getBoolean("new_moon", true)},${p.getBoolean("full_moon", true)}"
    }

    fun configureReminder(hour: Int, minute: Int, newMoon: Boolean, fullMoon: Boolean) {
        val h = hour.coerceIn(0, 23)
        val m = minute.coerceIn(0, 59)
        getSharedPreferences("reminder", MODE_PRIVATE).edit()
            .putInt("hour", h).putInt("minute", m)
            .putBoolean("new_moon", newMoon).putBoolean("full_moon", fullMoon).apply()
        Reminder.schedule(this)
    }

    /** Được gọi từ Rust (JNI). Mở trang Tự khởi động của Xiaomi, không được thì mở thông tin ứng dụng. */
    fun openXiaomiSettings() {
        runOnUiThread {
            val miui = Intent().setComponent(
                ComponentName("com.miui.securitycenter", "com.miui.permcenter.autostart.AutoStartManagementActivity")
            )
            try { startActivity(miui) } catch (e: Exception) {
                startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName")))
            }
        }
    }
}
