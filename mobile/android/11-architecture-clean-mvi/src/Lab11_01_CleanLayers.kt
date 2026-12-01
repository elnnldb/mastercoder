package lab11

import mastercoder.Assert

/**
 * Lab11-01-CleanLayers
 *
 * WHY: Domain depends on ports; data implements them.
 * WORKED EXAMPLE: transfer via port
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab11_01_CleanLayers {

    interface Ledger { fun balance(id: String): Int; fun set(id: String, v: Int) }
    class InMemoryLedger : Ledger {
        private val m = mutableMapOf<String, Int>()
        override fun balance(id: String) = m[id] ?: 0
        override fun set(id: String, v: Int) { m[id] = v }
    }
    class Transfer(private val ledger: Ledger) {
        fun invoke(from: String, to: String, amount: Int) {
            require(amount > 0)
            require(ledger.balance(from) >= amount)
            ledger.set(from, ledger.balance(from) - amount)
            ledger.set(to, ledger.balance(to) + amount)
        }
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val ledger = InMemoryLedger()
        ledger.set("a", 100)
        Transfer(ledger).invoke("a", "b", 40)
        Assert.eq(60, ledger.balance("a"))
        Assert.eq(40, ledger.balance("b"))

        Assert.ok("lab11_01_cleanlayers")
    }
}
