package lab00

import mastercoder.Assert

/**
 * Lab 00-02 — lateinit & definite assignment
 *
 * WHY: Frameworks force two-phase init; misuse → UninitializedPropertyAccessException.
 * WORKED EXAMPLE: bootstrap then read; unread lateinit throws.
 * HARD MODE: Wipe; rebuild blind.
 */
class Config {
    lateinit var env: String

    fun bootstrap(environment: String) {
        env = environment
    }

    fun getEnvironment(): String = env
}

object Lab00_02_Lateinit {
    fun sumBranches(left: Boolean): Int {
        val a: Int
        val b: Int
        if (left) {
            a = 1
            b = 2
        } else {
            a = 3
            b = 4
        }
        return a + b
    }

    @JvmStatic
    fun main(args: Array<String>) {
        val c = Config()
        c.bootstrap("prod")
        Assert.eq("prod", c.getEnvironment())
        Assert.fails<UninitializedPropertyAccessException> { Config().getEnvironment() }
        Assert.eq(3, sumBranches(true))
        Assert.eq(7, sumBranches(false))
        Assert.ok("lab_00_02")
    }
}
