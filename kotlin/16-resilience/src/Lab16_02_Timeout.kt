package lab16

import mastercoder.Assert
import kotlinx.coroutines.*
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Lab 16-02 — timeout + cancel
 *
 * WHY: Unbounded suspend hangs requests; timeouts must cancel the work.
 * WORKED EXAMPLE: timed short → value; timed too short → null / TimeoutCancellation;
 * slow work observes cancel.
 * HARD MODE: Wipe; rebuild blind. Compose with circuit breaker.
 */
object Lab16_02_Timeout {
    fun timedOrNull(timeoutMs: Long, workMs: Long): String? = runBlocking {
        withTimeoutOrNull(timeoutMs) {
            delay(workMs)
            "done"
        }
    }

    fun timedCancelsWork(timeoutMs: Long, workMs: Long): Boolean = runBlocking {
        val cancelled = AtomicBoolean(false)
        try {
            withTimeout(timeoutMs) {
                try {
                    delay(workMs)
                } catch (e: CancellationException) {
                    cancelled.set(true)
                    throw e
                }
            }
        } catch (_: TimeoutCancellationException) {
            // expected
        }
        delay(10)
        cancelled.get()
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(null, timedOrNull(20, 200))
        Assert.eq("done", timedOrNull(200, 20))
        Assert.isTrue(timedCancelsWork(30, 500), "work should observe cancel")
        Assert.ok("lab_16_02")
    }
}
