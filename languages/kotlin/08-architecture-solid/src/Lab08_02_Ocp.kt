package lab08

import mastercoder.Assert

/**
 * Lab 08-02 — OCP strategy
 *
 * WHY: when on discount type grows forever; strategy plugs new policies.
 * WORKED EXAMPLE: 10% off 200=180.
 * HARD MODE: Wipe; rebuild blind.
 */
fun interface Discount {
    fun apply(amountCents: Int): Int
}

object NoDiscount : Discount {
    override fun apply(amountCents: Int) = amountCents
}

class PercentOff(private val percent: Int) : Discount {
    override fun apply(amountCents: Int) = amountCents - amountCents * percent / 100
}

fun checkout(amountCents: Int, discount: Discount) = discount.apply(amountCents)

object Lab08_02_Ocp {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(200, checkout(200, NoDiscount))
        Assert.eq(180, checkout(200, PercentOff(10)))
        Assert.ok("lab_08_02")
    }
}
