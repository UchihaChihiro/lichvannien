package vn.lichvn

object Native {
    init { System.loadLibrary("lichvn") }
    @JvmStatic external fun nextReminder(fromMs: Long): Long
    @JvmStatic external fun reminderText(atMs: Long): String
}
