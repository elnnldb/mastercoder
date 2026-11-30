package lab01

import mastercoder.Assert

/**
 * Lab 01-02 — extensions & scope functions
 *
 * WHY: Extensions keep types slim; scope functions clarify null/setup pipelines.
 * WORKED EXAMPLE: "  ada  ".normalized()="ADA"; buildUser fills name.
 * HARD MODE: Wipe; rebuild blind.
 */
fun String.normalized(): String = trim().uppercase()

data class User(var name: String = "", var age: Int = 0)

object Lab01_02_Extensions {
    fun buildUser(raw: String?): User? =
        raw?.normalized()?.takeIf { it.isNotEmpty() }?.let { n ->
            User().apply {
                name = n
                age = 1
            }
        }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq("ADA", "  ada  ".normalized())
        Assert.eq(User("ADA", 1), buildUser(" ada "))
        Assert.eq(null, buildUser("  "))
        Assert.ok("lab_01_02")
    }
}
