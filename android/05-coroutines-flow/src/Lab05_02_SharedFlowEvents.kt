package lab05

import mastercoder.Assert
import kotlinx.coroutines.async
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield

/**
 * Lab 05-02 — SharedFlow one-shot UI events
 *
 * WHY: UI events (nav, snackbar) are one-shot; SharedFlow with replay=0 models them.
 * WORKED EXAMPLE: emit("nav") is received once by a collector.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab05_02_SharedFlowEvents {

    class EventBus<T> {
        private val bus = MutableSharedFlow<T>(
            replay = 0,
            extraBufferCapacity = 16,
            onBufferOverflow = BufferOverflow.DROP_OLDEST,
        )

        suspend fun emit(v: T) {
            bus.emit(v)
        }

        val events = bus
    }

    fun takeOne(bus: EventBus<String>, value: String): String = runBlocking {
        val pending = async { bus.events.first() }
        yield() // ensure collector is subscribed before emit
        bus.emit(value)
        pending.await()
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq("nav", takeOne(EventBus(), "nav"))
        Assert.eq("toast", takeOne(EventBus(), "toast"))
        Assert.ok("lab_05_02")
    }
}
