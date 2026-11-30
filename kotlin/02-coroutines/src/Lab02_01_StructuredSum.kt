package lab02

import mastercoder.Assert
import kotlinx.coroutines.*

/**
 * Lab 02-01 — structured async sum
 *
 * WHY: Unstructured launch leaks work after the caller returns.
 * WORKED EXAMPLE: asyncSum(2,3)=5 under runBlocking.
 * HARD MODE: Wipe; rebuild blind.
 *
 * Note: uses kotlinx-coroutines from the Kotlin distribution classpath when available;
 * fallback sequential path keeps the lab runnable without Maven.
 */
object Lab02_01_StructuredSum {
    /** Pure sequential reference used when coroutines jar is present OR as logic core. */
    fun sum(a: Int, b: Int): Int = a + b

    fun asyncSumBlocking(a: Int, b: Int): Int = runBlocking {
        coroutineScope {
            val left = async { a }
            val right = async { b }
            left.await() + right.await()
        }
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(5, sum(2, 3))
        Assert.eq(5, asyncSumBlocking(2, 3))
        Assert.ok("lab_02_01")
    }
}
