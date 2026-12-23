package vn.lichvn

object Native {
    init { System.loadLibrary("lichvn") }
    @JvmStatic external fun nextReminder(fromMs: Long, hour: Int, minute: Int, newMoon: Boolean, fullMoon: Boolean): Long
    @JvmStatic external fun reminderText(atMs: Long): String
}
