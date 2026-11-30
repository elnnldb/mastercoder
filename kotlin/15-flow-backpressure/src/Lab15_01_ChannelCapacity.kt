package lab15

import mastercoder.Assert
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.Channel
import java.util.concurrent.atomic.AtomicInteger

/**
 * Lab 15-01 — channel capacity / buffer
 *
 * WHY: Unbounded queues hide overload; bounded capacity forces backpressure.
 * WORKED EXAMPLE: capacity=2 accepts two sends without receiver; third send
 * with trySend fails; receive drains in order.
 * HARD MODE: Wipe; rebuild blind. Compare conflated vs buffered.
 */
object Lab15_01_ChannelCapacity {
    fun fillBuffered(capacity: Int, values: List<Int>): List<Boolean> = runBlocking {
        val ch = Channel<Int>(capacity = capacity)
        val accepted = values.map { ch.trySend(it).isSuccess }
        ch.close()
        accepted
    }

    fun drain(capacity: Int, values: List<Int>): List<Int> = runBlocking {
        val ch = Channel<Int>(capacity = capacity)
        for (v in values) {
            check(ch.trySend(v).isSuccess) { "buffer full for $v" }
        }
        ch.close()
        buildList {
            for (v in ch) add(v)
        }
    }

    fun backpressureSuspends(capacity: Int): Int = runBlocking {
        val ch = Channel<Int>(capacity)
        val sent = AtomicInteger(0)
        val producer = launch {
            for (i in 1..10) {
                ch.send(i) // suspends when full
                sent.incrementAndGet()
            }
            ch.close()
        }
        yield()
        delay(20)
        val beforeReceive = sent.get()
        // With capacity N, producer can send N without a receiver (or N+0).
        // After brief delay, sent should equal capacity (blocked on next send).
        Assert.isTrue(beforeReceive == capacity, "expected sent=$capacity got=$beforeReceive")
        ch.receive()
        delay(20)
        producer.cancelAndJoin()
        beforeReceive
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(listOf(true, true, false), fillBuffered(2, listOf(1, 2, 3)))
        Assert.eq(listOf(10, 20), drain(2, listOf(10, 20)))
        Assert.eq(2, backpressureSuspends(2))
        Assert.ok("lab_15_01")
    }
}
