package lab04

import mastercoder.Assert

/**
 * Lab 04-02 — in variance
 *
 * WHY: Comparator<Number> should accept Int arguments (consumer).
 * WORKED EXAMPLE: maxWith(listOf(1,3,2), naturalOrder)=3.
 * HARD MODE: Wipe; rebuild blind.
 */
fun interface InComparator<in T> {
    fun compare(a: T, b: T): Int
}

object Lab04_02_InComparator {
    fun <T> maxWith(items: List<T>, cmp: InComparator<T>): T {
        require(items.isNotEmpty())
        var best = items[0]
        for (i in 1 until items.size) {
            if (cmp.compare(items[i], best) > 0) best = items[i]
        }
        return best
    }

    @JvmStatic
    fun main(args: Array<String>) {
        val numCmp = InComparator<Number> { a, b -> a.toDouble().compareTo(b.toDouble()) }
        Assert.eq(3, maxWith(listOf(1, 3, 2), numCmp))
        Assert.ok("lab_04_02")
    }
}
