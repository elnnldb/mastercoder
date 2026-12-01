package lab09

import mastercoder.Assert

/**
 * Lab 09-01 — factory
 *
 * WHY: Call-site when(kind) duplicates forever.
 * WORKED EXAMPLE: json/xml parsers.
 * HARD MODE: Wipe; rebuild blind.
 */
fun interface Parser {
    fun parse(raw: String?): Int
}

fun parserFor(kind: String): Parser =
    when (kind) {
        "json" -> Parser { it?.length ?: 0 }
        "xml" -> Parser { it?.trim()?.length ?: 0 }
        else -> throw IllegalArgumentException("kind $kind")
    }

object Lab09_01_Factory {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(5, parserFor("json").parse("abcde"))
        Assert.eq(3, parserFor("xml").parse("  hey "))
        Assert.fails<IllegalArgumentException> { parserFor("yaml") }
        Assert.ok("lab_09_01")
    }
}
