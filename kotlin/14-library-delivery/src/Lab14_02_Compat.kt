package lab14

import mastercoder.Assert

/**
 * Lab 14-02 — API compat
 *
 * WHY: CI should fail when exported names disappear.
 * WORKED EXAMPLE: missing B when dropped.
 * HARD MODE: Wipe; rebuild blind.
 */
fun missing(previous: Set<String>, current: Set<String>): Set<String> =
    previous.filterNot { it in current }.toSet()

fun isCompatible(previous: Set<String>, current: Set<String>): Boolean =
    missing(previous, current).isEmpty()

object Lab14_02_Compat {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.isTrue(isCompatible(setOf("A", "B"), setOf("A", "B", "C")), "add")
        Assert.eq(setOf("B"), missing(setOf("A", "B"), setOf("A")))
        Assert.isTrue(!isCompatible(setOf("A", "B"), setOf("A")), "drop")
        Assert.ok("lab_14_02")
    }
}
