package lab06

import mastercoder.Assert

/**
 * Lab 06-02 — shared pure domain
 *
 * WHY: Multiplatform value is shared business rules, not shared UI widgets.
 * WORKED EXAMPLE: Price.cents(199).format()="$1.99".
 * HARD MODE: Wipe; rebuild blind.
 */
data class Price(val cents: Int) {
    init {
        require(cents >= 0)
    }

    fun format(): String {
        val dollars = cents / 100
        val rem = cents % 100
        return "$" + dollars + "." + rem.toString().padStart(2, '0')
    }
}

object Lab06_02_SharedDomain {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq("$1.99", Price(199).format())
        Assert.eq("$0.05", Price(5).format())
        Assert.fails<IllegalArgumentException> { Price(-1) }
        Assert.ok("lab_06_02")
    }
}
