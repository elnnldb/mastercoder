package lab16

import mastercoder.Assert

/**
 * Lab 16-01 — circuit breaker
 *
 * WHY: Calling a dying dependency forever amplifies outages; fail-fast when open.
 * WORKED EXAMPLE: opens after 2 failures; rejects; half-open success closes.
 * HARD MODE: Wipe; rebuild blind. Add sliding window.
 */
enum class BreakerState { CLOSED, OPEN, HALF_OPEN }

class OpenCircuitException : RuntimeException("circuit open")

class CircuitBreaker(
    private val failureThreshold: Int,
    private val openMillis: Long,
    private val clock: () -> Long = { System.currentTimeMillis() },
) {
    init {
        require(failureThreshold >= 1)
    }

    private var state: BreakerState = BreakerState.CLOSED
    private var failures = 0
    private var openedAt = 0L

    fun state(): BreakerState {
        maybeHalfOpen()
        return state
    }

    fun <T> call(action: () -> T): T {
        maybeHalfOpen()
        if (state == BreakerState.OPEN) throw OpenCircuitException()
        return try {
            val result = action()
            onSuccess()
            result
        } catch (e: RuntimeException) {
            onFailure()
            throw e
        }
    }

    private fun maybeHalfOpen() {
        if (state == BreakerState.OPEN && clock() - openedAt >= openMillis) {
            state = BreakerState.HALF_OPEN
        }
    }

    private fun onSuccess() {
        failures = 0
        state = BreakerState.CLOSED
    }

    private fun onFailure() {
        failures++
        if (state == BreakerState.HALF_OPEN || failures >= failureThreshold) {
            state = BreakerState.OPEN
            openedAt = clock()
        }
    }
}

object Lab16_01_CircuitBreaker {
    @JvmStatic
    fun main(args: Array<String>) {
        var now = 0L
        val cb = CircuitBreaker(failureThreshold = 2, openMillis = 100, clock = { now })

        Assert.fails<IllegalStateException> {
            cb.call { error("boom") }
        }
        Assert.eq(BreakerState.CLOSED, cb.state())
        Assert.fails<IllegalStateException> {
            cb.call { error("boom") }
        }
        Assert.eq(BreakerState.OPEN, cb.state())

        Assert.fails<OpenCircuitException> {
            cb.call<String> { error("should not execute while open") }
        }

        now += 100
        Assert.eq(BreakerState.HALF_OPEN, cb.state())
        Assert.eq("ok", cb.call { "ok" })
        Assert.eq(BreakerState.CLOSED, cb.state())
        Assert.ok("lab_16_01")
    }
}
