package lab10

import mastercoder.Assert

/**
 * Lab 10-02 — fake port
 *
 * WHY: Real email in unit tests is flaky.
 * WORKED EXAMPLE: OrderService records via FakeMailer.
 * HARD MODE: Wipe; rebuild blind.
 */
fun interface Mailer {
    fun send(to: String, body: String)
}

class FakeMailer : Mailer {
    val sent = mutableListOf<String>()
    override fun send(to: String, body: String) {
        sent += "$to:$body"
    }
}

class OrderService(private val mailer: Mailer) {
    fun place(email: String, item: String) {
        mailer.send(email, "ordered:$item")
    }
}

object Lab10_02_Fake {
    @JvmStatic
    fun main(args: Array<String>) {
        val fake = FakeMailer()
        OrderService(fake).place("a@b.c", "book")
        Assert.eq(listOf("a@b.c:ordered:book"), fake.sent)
        Assert.ok("lab_10_02")
    }
}
