package lab04

import mastercoder.Assert

/**
 * Lab 04-01 — out variance
 *
 * WHY: Without out, Box<Int> cannot be Box<Number> for read-only use.
 * WORKED EXAMPLE: read(Box(1)) as Number works via out.
 * HARD MODE: Wipe; rebuild blind.
 */
class Box<out T>(val value: T)

object Lab04_01_OutBox {
    fun readNumber(box: Box<Number>): Number = box.value

    @JvmStatic
    fun main(args: Array<String>) {
        val bi: Box<Int> = Box(42)
        val bn: Box<Number> = bi // covariance via out
        Assert.eq(42, readNumber(bn))
        Assert.ok("lab_04_01")
    }
}
