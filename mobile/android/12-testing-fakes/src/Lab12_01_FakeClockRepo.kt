package lab12

import mastercoder.Assert

/**
 * Lab12-01-FakeClockRepo
 *
 * WHY: Time and IO must be faked for deterministic tests.
 * WORKED EXAMPLE: advance clock; repo uses now()
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab12_01_FakeClockRepo {

    interface Clock { fun nowMillis(): Long }
    class FakeClock(var now: Long) : Clock {
        override fun nowMillis() = now
        fun advance(ms: Long) { now += ms }
    }
    class ExpiringToken(private val clock: Clock, private val ttlMs: Long) {
        private var issuedAt = 0L
        fun issue() { issuedAt = clock.nowMillis() }
        fun valid(): Boolean = clock.nowMillis() - issuedAt < ttlMs
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val clock = FakeClock(1000)
        val tok = ExpiringToken(clock, ttlMs = 500)
        tok.issue()
        Assert.isTrue(tok.valid(), "fresh")
        clock.advance(600)
        Assert.isTrue(!tok.valid(), "expired")

        Assert.ok("lab12_01_fakeclockrepo")
    }
}
