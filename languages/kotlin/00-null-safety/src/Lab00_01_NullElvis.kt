package lab00

import mastercoder.Assert

/**
 * Lab 00-01 — null promotion & elvis
 *
 * WHY: Unchecked nulls from APIs become NPEs in production.
 * WORKED EXAMPLE: lenOrZero(null)=0; requireName("Ada")="Ada".
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab00_01_NullElvis {
    fun lenOrZero(s: String?): Int = s?.length ?: 0

    fun requireName(name: String?): String =
        name?.takeIf { it.isNotBlank() } ?: throw IllegalArgumentException("name")

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(0, lenOrZero(null))
        Assert.eq(3, lenOrZero("hey"))
        Assert.eq("Ada", requireName("Ada"))
        Assert.fails<IllegalArgumentException> { requireName("  ") }
        Assert.ok("lab_00_01")
    }
}
