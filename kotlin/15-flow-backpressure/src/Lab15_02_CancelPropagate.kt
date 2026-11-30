package lab15

import mastercoder.Assert
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.produce
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger

/**
 * Lab 15-02 — cancel propagation
 *
 * WHY: Consumer cancel must stop the producer or work leaks after the caller leaves.
 * WORKED EXAMPLE: produce numbers; cancel consumer → producer sees cancel / channel closed.
 * HARD MODE: Wipe; rebuild blind. Use Flow + cancellable() operators.
 */
@OptIn(ExperimentalCoroutinesApi::class)
object Lab15_02_CancelPropagate {
    data class Probe(val produced: AtomicInteger, val producerCancelled: AtomicBoolean)

    fun consumeThenCancel(take: Int): Probe = runBlocking {
        val produced = AtomicInteger(0)
        val producerCancelled = AtomicBoolean(false)
        val ch = produce(capacity = 0) {
            try {
                var n = 0
                while (true) {
                    send(n++)
                    produced.incrementAndGet()
                }
            } catch (e: CancellationException) {
                producerCancelled.set(true)
                throw e
            }
        }
        repeat(take) { ch.receive() }
        ch.cancel()
        // give producer a moment to observe cancel
        delay(30)
        Probe(produced, producerCancelled)
    }

    fun parentCancelStopsChildren(): Boolean = runBlocking {
        val childRan = AtomicBoolean(false)
        val childCancelled = AtomicBoolean(false)
        val parent = launch {
            launch {
                try {
                    delay(500)
                    childRan.set(true)
                } catch (e: CancellationException) {
                    childCancelled.set(true)
                    throw e
                }
            }
            delay(30)
        }
        delay(10)
        parent.cancelAndJoin()
        delay(20)
        !childRan.get() && childCancelled.get()
    }

    @JvmStatic
    fun main(args: Array<String>) {
        val probe = consumeThenCancel(3)
        Assert.isTrue(probe.produced.get() >= 3, "produced=${probe.produced.get()}")
        Assert.isTrue(probe.producerCancelled.get(), "producer should observe cancel")
        Assert.isTrue(parentCancelStopsChildren(), "parent cancel must cancel children")
        Assert.ok("lab_15_02")
    }
}
