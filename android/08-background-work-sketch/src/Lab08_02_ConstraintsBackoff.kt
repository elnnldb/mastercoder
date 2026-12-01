package lab08

import mastercoder.Assert

/**
 * Lab08-02-ConstraintsBackoff
 *
 * WHY: Constraints + exponential backoff prevent battery abuse.
 * WORKED EXAMPLE: nextDelay doubles until cap
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab08_02_ConstraintsBackoff {

    data class Constraints(val requireWifi: Boolean, val requireCharging: Boolean)

    fun constraintsMet(c: Constraints, wifi: Boolean, charging: Boolean): Boolean =
        (!c.requireWifi || wifi) && (!c.requireCharging || charging)

    fun nextBackoff(attempt: Int, initialMs: Long = 1000, capMs: Long = 8000): Long {
        var d = initialMs
        repeat(attempt.coerceAtLeast(0)) { d = (d * 2).coerceAtMost(capMs) }
        return d
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.isTrue(constraintsMet(Constraints(true, true), wifi = true, charging = true), "met")
        Assert.isTrue(!constraintsMet(Constraints(true, false), wifi = false, charging = true), "wifi")
        Assert.eq(1000L, nextBackoff(0))
        Assert.eq(4000L, nextBackoff(2))
        Assert.eq(8000L, nextBackoff(10))

        Assert.ok("lab08_02_constraintsbackoff")
    }
}
