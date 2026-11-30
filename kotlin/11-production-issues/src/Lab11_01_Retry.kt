package lab11

import mastercoder.Assert

/**
 * Lab 11-01 — retry budget
 *
 * WHY: Infinite retry amplifies outages.
 * WORKED EXAMPLE: succeeds on 3rd attempt.
 * HARD MODE: Wipe; rebuild blind.
 */
fun <T> retry(maxAttempts: Int, action: () -> T): T {
    require(maxAttempts >= 1)
    var last: RuntimeException? = null
    repeat(maxAttempts) {
        try {
            return action()
        } catch (e: RuntimeException) {
            last = e
        }
    }
    throw last!!
}

object Lab11_01_Retry {
    @JvmStatic
    fun main(args: Array<String>) {
        var n = 0
        val ok = retry(3) {
            n++
            if (n < 3) error("flaky")
            "ok"
        }
        Assert.eq("ok", ok)
        Assert.eq(3, n)
        var m = 0
        Assert.fails<IllegalStateException> {
            retry(2) {
                m++
                error("nope")
            }
        }
        Assert.eq(2, m)
        Assert.ok("lab_11_01")
    }
}
