package lab11

import mastercoder.Assert

/**
 * Lab 11-02 — settle batch
 *
 * WHY: One bad item must not discard successes.
 * WORKED EXAMPLE: 10/x on [1,0,2].
 * HARD MODE: Wipe; rebuild blind.
 */
data class Outcome<T>(val ok: List<T>, val errors: List<String>)

fun <A, B> settle(items: List<A>, fn: (A) -> B): Outcome<B> {
    val ok = mutableListOf<B>()
    val errors = mutableListOf<String>()
    for (item in items) {
        try {
            ok += fn(item)
        } catch (e: RuntimeException) {
            errors += "$item:${e.message}"
        }
    }
    return Outcome(ok.toList(), errors.toList())
}

object Lab11_02_Settle {
    @JvmStatic
    fun main(args: Array<String>) {
        val o = settle(listOf(1, 0, 2)) { 10 / it }
        Assert.eq(listOf(10, 5), o.ok)
        Assert.eq(1, o.errors.size)
        Assert.isTrue(o.errors[0].startsWith("0:"), "err")
        Assert.ok("lab_11_02")
    }
}
