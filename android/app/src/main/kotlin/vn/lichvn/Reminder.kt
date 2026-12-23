package vn.lichvn

import android.app.*
import android.content.*
import android.os.Build

object Reminder {
    private const val CH = "lunar"

    /** Lên lịch mùng 1/rằm theo giờ người dùng chọn; cài lại sau khi báo hoặc khởi động máy. */
    fun schedule(ctx: Context) {
        val p = ctx.getSharedPreferences("reminder", Context.MODE_PRIVATE)
        val hour = p.getInt("hour", 7)
        val minute = p.getInt("minute", 0)
        val newMoon = p.getBoolean("new_moon", true)
        val fullMoon = p.getBoolean("full_moon", true)
        if (!newMoon && !fullMoon) {
            ctx.getSystemService(AlarmManager::class.java).cancel(pending(ctx))
            return
        }
        val at = Native.nextReminder(System.currentTimeMillis(), hour, minute, newMoon, fullMoon)
        if (at <= 0L) return
        val am = ctx.getSystemService(AlarmManager::class.java)
        val pi = PendingIntent.getBroadcast(ctx, 1, Intent(ctx, AlarmReceiver::class.java).putExtra("at", at),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        try { am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi) }
        catch (e: SecurityException) { am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi) }
    }

    private fun pending(ctx: Context): PendingIntent = PendingIntent.getBroadcast(ctx, 1,
        Intent(ctx, AlarmReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)

    fun notify(ctx: Context, at: Long) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CH, "Nhắc ngày âm lịch", NotificationManager.IMPORTANCE_HIGH))
        val parts = Native.reminderText(at).split("\n", limit = 2)
        val open = PendingIntent.getActivity(ctx, 0, Intent(ctx, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val n = Notification.Builder(ctx, CH).setSmallIcon(android.R.drawable.ic_menu_my_calendar)
            .setContentTitle(parts[0]).setContentText(parts.getOrElse(1) { "" })
            .setStyle(Notification.BigTextStyle().bigText(parts.getOrElse(1) { "" }))
            .setContentIntent(open).setAutoCancel(true).build()
        nm.notify((at / 86_400_000L).toInt(), n)
    }
}

class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, i: Intent) {
        val at = i.getLongExtra("at", 0L)
        if (at > 0L) Reminder.notify(ctx, at)
        Reminder.schedule(ctx)
    }
}

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, i: Intent) = Reminder.schedule(ctx)
}
