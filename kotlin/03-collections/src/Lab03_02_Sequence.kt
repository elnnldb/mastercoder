package lab03

import mastercoder.Assert

/**
 * Lab 03-02 — sequence pipeline
 *
 * WHY: Eager map/filter on large inputs allocates intermediates.
 * WORKED EXAMPLE: evenSquares(1..6)=listOf(4,16,36).
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab03_02_Sequence {
    fun evenSquares(xs: Iterable<Int>): List<Int> =
        xs.asSequence()
            .filter { it % 2 == 0 }
            .map { it * it }
            .toList()

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(listOf(4, 16, 36), evenSquares(1..6))
        Assert.ok("lab_03_02")
    }
}
