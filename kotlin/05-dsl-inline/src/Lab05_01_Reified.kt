package lab05

import mastercoder.Assert

/**
 * Lab 05-01 — inline reified
 *
 * WHY: Without reified you cannot check T at runtime cleanly.
 * WORKED EXAMPLE: filterIs<String>(listOf(1,"a",2,"b"))=["a","b"].
 * HARD MODE: Wipe; rebuild blind.
 */
inline fun <reified T> filterIs(items: List<*>): List<T> =
    items.mapNotNull { it as? T }

object Lab05_01_Reified {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(listOf("a", "b"), filterIs<String>(listOf(1, "a", 2, "b")))
        Assert.ok("lab_05_01")
    }
}
