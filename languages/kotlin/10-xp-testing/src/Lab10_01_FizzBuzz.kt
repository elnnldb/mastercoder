package lab10

import mastercoder.Assert

/**
 * Lab 10-01 — TDD FizzBuzz
 *
 * WHY: Tiny red-green-refactor practice.
 * WORKED EXAMPLE: 15 → FizzBuzz.
 * HARD MODE: Wipe; tests-first rebuild.
 */
fun fizzBuzz(n: Int): String =
    when {
        n % 15 == 0 -> "FizzBuzz"
        n % 3 == 0 -> "Fizz"
        n % 5 == 0 -> "Buzz"
        else -> n.toString()
    }

object Lab10_01_FizzBuzz {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq("1", fizzBuzz(1))
        Assert.eq("Fizz", fizzBuzz(3))
        Assert.eq("Buzz", fizzBuzz(5))
        Assert.eq("FizzBuzz", fizzBuzz(15))
        Assert.ok("lab_10_01")
    }
}
