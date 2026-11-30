package mastercoder

/** Tiny assert harness — no JUnit jar required. */
object Assert {
    fun eq(expected: Any?, actual: Any?) {
        if (expected != actual) {
            throw AssertionError("expected=$expected actual=$actual")
        }
    }

    fun eq(expected: Double, actual: Double, eps: Double) {
        if (kotlin.math.abs(expected - actual) > eps) {
            throw AssertionError("expected=$expected actual=$actual")
        }
    }

    fun isTrue(cond: Boolean, msg: String) {
        if (!cond) throw AssertionError(msg)
    }

    inline fun <reified T : Throwable> fails(block: () -> Unit) {
        try {
            block()
            throw AssertionError("expected ${T::class.simpleName}")
        } catch (t: Throwable) {
            if (t is AssertionError && t.message?.startsWith("expected") == true) throw t
            if (t !is T) throw AssertionError("expected ${T::class.simpleName} got $t")
        }
    }

    fun ok(lab: String) {
        println("OK $lab")
    }
}
