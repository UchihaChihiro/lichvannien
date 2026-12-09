package vn.lichvn

import android.app.*
import android.content.*
import android.os.Build

object Reminder {
    private const val CH = "lunar"

    /** Đặt báo thức cho mùng 1/rằm kế tiếp (07:00 giờ VN). Gọi lại mỗi khi mở app, khởi động máy, sau mỗi lần báo. */
    fun schedule(ctx: Context) {
        val at = Native.nextReminder(System.currentTimeMillis())
        if (at <= 0L) return
        val am = ctx.getSystemService(AlarmManager::class.java)
        val pi = PendingIntent.getBroadcast(
            ctx, 1, Intent(ctx, AlarmReceiver::class.java).putExtra("at", at),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        try {
            am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        } catch (e: SecurityException) {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        }
    }

    fun notify(ctx: Context, at: Long) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(
            NotificationChannel(CH, "Mùng 1 & Rằm", NotificationManager.IMPORTANCE_HIGH)
        )
        val (title, body) = Native.reminderText(at).split("\n", limit = 2).let { it[0] to it.getOrElse(1) { "" } }
        val open = PendingIntent.getActivity(
            ctx, 0, Intent(ctx, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE
        )
        val n = Notification.Builder(ctx, CH)
            .setSmallIcon(android.R.drawable.ic_menu_my_calendar)
            .setContentTitle(title).setContentText(body)
            .setStyle(Notification.BigTextStyle().bigText(body))
            .setContentIntent(open).setAutoCancel(true).build()
        nm.notify((at / 86_400_000L).toInt(), n)
    }
}

class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, i: Intent) {
        val at = i.getLongExtra("at", 0L)
        if (at > 0L) Reminder.notify(ctx, at)
        Reminder.schedule(ctx) // đặt lịch cho lần kế tiếp
    }
}

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, i: Intent) = Reminder.schedule(ctx)
}
