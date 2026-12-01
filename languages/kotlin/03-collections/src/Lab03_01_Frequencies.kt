package lab03

import mastercoder.Assert

/**
 * Lab 03-01 — frequencies
 *
 * WHY: Manual nested maps are error-prone; groupBy/eachCount is the idiom.
 * WORKED EXAMPLE: frequencies(["a","b","a"]) a=2,b=1.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab03_01_Frequencies {
    fun frequencies(words: List<String>): Map<String, Int> =
        words.groupingBy { it }.eachCount()

    @JvmStatic
    fun main(args: Array<String>) {
        val f = frequencies(listOf("a", "b", "a"))
        Assert.eq(2, f["a"])
        Assert.eq(1, f["b"])
        Assert.ok("lab_03_01")
    }
}
