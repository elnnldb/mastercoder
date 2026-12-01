package lab12

import mastercoder.Assert

/**
 * Lab12-02-SpyLogger
 *
 * WHY: Spies assert collaboration without real Logcat.
 * WORKED EXAMPLE: warn called once
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab12_02_SpyLogger {

    interface Logger { fun warn(msg: String) }
    class SpyLogger : Logger {
        val warnings = mutableListOf<String>()
        override fun warn(msg: String) { warnings += msg }
    }
    fun withdraw(balance: Int, amount: Int, log: Logger): Int {
        if (amount > balance) {
            log.warn("insufficient")
            return balance
        }
        return balance - amount
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val spy = SpyLogger()
        Assert.eq(100, withdraw(100, 150, spy))
        Assert.eq(listOf("insufficient"), spy.warnings)

        Assert.ok("lab12_02_spylogger")
    }
}
