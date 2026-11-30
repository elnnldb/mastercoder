package lab02

import mastercoder.Assert
import kotlinx.coroutines.*

/**
 * Lab 02-02 — timeout model
 *
 * WHY: Unbounded suspend → stuck requests; timeouts must cancel work.
 * WORKED EXAMPLE: withTimeoutOrNull short → null; long enough → value.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab02_02_Timeout {
    fun timed(ms: Long, workMs: Long): String? = runBlocking {
        withTimeoutOrNull(ms) {
            delay(workMs)
            "done"
        }
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(null, timed(20, 200))
        Assert.eq("done", timed(200, 20))
        Assert.ok("lab_02_02")
    }
}
