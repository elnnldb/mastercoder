package lab12

import mastercoder.Assert

/**
 * Lab 12-01 — classpath first-wins model
 *
 * WHY: Duplicate artifacts → silent wrong class.
 * WORKED EXAMPLE: a:1 wins over a:2.
 * HARD MODE: Wipe; rebuild blind.
 */
fun resolve(entries: List<String>): List<String> {
    val seen = linkedSetOf<String>()
    val out = mutableListOf<String>()
    for (e in entries) {
        val id = e.substringBefore(':')
        if (seen.add(id)) out += e
    }
    return out
}

object Lab12_01_Classpath {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(listOf("a:1", "b:1"), resolve(listOf("a:1", "b:1", "a:2")))
        Assert.ok("lab_12_01")
    }
}
