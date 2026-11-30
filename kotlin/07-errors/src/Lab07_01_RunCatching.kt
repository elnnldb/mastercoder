package lab07

import mastercoder.Assert

/**
 * Lab 07-01 — runCatching boundary
 *
 * WHY: Raw exceptions leak IO details; map at the edge.
 * WORKED EXAMPLE: parse("9")=9; parse("z") failure message.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab07_01_RunCatching {
    fun parseInt(raw: String): Result<Int> =
        runCatching { raw.toInt() }.mapCatching {
            require(it >= 0) { "neg" }
            it
        }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(9, parseInt("9").getOrThrow())
        Assert.isTrue(parseInt("z").isFailure, "bad")
        Assert.isTrue(parseInt("-1").isFailure, "neg")
        Assert.ok("lab_07_01")
    }
}
