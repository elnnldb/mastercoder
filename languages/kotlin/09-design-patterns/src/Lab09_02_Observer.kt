package lab09

import mastercoder.Assert

/**
 * Lab 09-02 — observer bus
 *
 * WHY: Hard-wired listeners couple modules; unsubscribe prevents leaks.
 * WORKED EXAMPLE: subscribe/publish/unsubscribe.
 * HARD MODE: Wipe; rebuild blind.
 */
class Bus {
    private val listeners = mutableListOf<(String) -> Unit>()

    fun subscribe(listener: (String) -> Unit): AutoCloseable {
        listeners += listener
        return AutoCloseable { listeners.remove(listener) }
    }

    fun publish(event: String) {
        listeners.toList().forEach { it(event) }
    }
}

object Lab09_02_Observer {
    @JvmStatic
    fun main(args: Array<String>) {
        val bus = Bus()
        val got = mutableListOf<String>()
        val sub = bus.subscribe { got += it }
        bus.publish("ping")
        Assert.eq(listOf("ping"), got)
        sub.close()
        bus.publish("pong")
        Assert.eq(listOf("ping"), got)
        Assert.ok("lab_09_02")
    }
}
