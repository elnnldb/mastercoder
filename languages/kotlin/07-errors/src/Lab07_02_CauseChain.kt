package lab07

import mastercoder.Assert

/**
 * Lab 07-02 — cause chains
 *
 * WHY: Wrapping without cause → production blind alleys.
 * WORKED EXAMPLE: DomainException cause is NumberFormatException.
 * HARD MODE: Wipe; rebuild blind.
 */
class DomainException(message: String, cause: Throwable? = null) : RuntimeException(message, cause)

object Lab07_02_CauseChain {
    fun parse(raw: String): Int =
        try {
            raw.toInt()
        } catch (e: NumberFormatException) {
            throw DomainException("invalid: $raw", e)
        }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(3, parse("3"))
        try {
            parse("x")
            throw AssertionError("expected")
        } catch (e: DomainException) {
            Assert.eq("invalid: x", e.message)
            Assert.isTrue(e.cause is NumberFormatException, "cause")
        }
        Assert.ok("lab_07_02")
    }
}
