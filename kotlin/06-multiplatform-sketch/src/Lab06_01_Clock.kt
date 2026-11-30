package lab06

import mastercoder.Assert

/**
 * Lab 06-01 — expect/actual sketch (JVM-only stand-in)
 *
 * WHY: Platform time APIs differ; common code needs a stable Clock port.
 * WORKED EXAMPLE: FixedClock(10).now()=10; elapsed 5.
 * HARD MODE: Wipe; rebuild blind.
 *
 * In real KMP: expect class Clock in common; actual on jvm/native/js.
 */
interface Clock {
    fun nowMillis(): Long
}

class FixedClock(private var now: Long) : Clock {
    override fun nowMillis(): Long = now
    fun advance(delta: Long) {
        now += delta
    }
}

fun elapsed(clock: Clock, start: Long): Long = clock.nowMillis() - start

object Lab06_01_Clock {
    @JvmStatic
    fun main(args: Array<String>) {
        val clock = FixedClock(10)
        Assert.eq(10L, clock.nowMillis())
        clock.advance(5)
        Assert.eq(5L, elapsed(clock, 10))
        Assert.ok("lab_06_01")
    }
}
