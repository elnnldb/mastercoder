package lab01

import mastercoder.Assert

/**
 * Lab 01-01 — sealed Result
 *
 * WHY: null/exception soup hides failure modes; sealed forces handling.
 * WORKED EXAMPLE: parse("7") Ok(7); parse("x") Err.
 * HARD MODE: Wipe; rebuild blind.
 */
sealed class Result<out T> {
    data class Ok<T>(val value: T) : Result<T>()
    data class Err(val message: String) : Result<Nothing>()
}

object Lab01_01_SealedResult {
    fun parseInt(raw: String): Result<Int> =
        raw.toIntOrNull()?.let { Result.Ok(it) } ?: Result.Err("bad: $raw")

    fun unwrapOr(r: Result<Int>, fallback: Int): Int =
        when (r) {
            is Result.Ok -> r.value
            is Result.Err -> fallback
        }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(7, unwrapOr(parseInt("7"), -1))
        Assert.eq(-1, unwrapOr(parseInt("x"), -1))
        Assert.ok("lab_01_01")
    }
}
