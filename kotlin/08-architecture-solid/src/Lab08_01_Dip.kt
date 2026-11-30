package lab08

import mastercoder.Assert

/**
 * Lab 08-01 — DIP ports
 *
 * WHY: Domain stuck on SQL cannot be unit-tested cleanly.
 * WORKED EXAMPLE: transfer 30 a→b.
 * HARD MODE: Wipe; rebuild blind.
 */
interface Accounts {
    fun get(id: String): Int
    fun set(id: String, balance: Int)
}

class InMemoryAccounts : Accounts {
    private val bal = mutableMapOf<String, Int>()
    override fun get(id: String) = bal[id] ?: 0
    override fun set(id: String, balance: Int) {
        bal[id] = balance
    }
}

class TransferService(private val accounts: Accounts) {
    fun transfer(from: String, to: String, amount: Int) {
        require(amount > 0)
        val src = accounts.get(from)
        check(src >= amount) { "insufficient" }
        accounts.set(from, src - amount)
        accounts.set(to, accounts.get(to) + amount)
    }
}

object Lab08_01_Dip {
    @JvmStatic
    fun main(args: Array<String>) {
        val acc = InMemoryAccounts()
        acc.set("a", 100)
        TransferService(acc).transfer("a", "b", 30)
        Assert.eq(70, acc.get("a"))
        Assert.eq(30, acc.get("b"))
        Assert.ok("lab_08_01")
    }
}
