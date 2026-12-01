package lab14

import mastercoder.Assert

/**
 * Lab14-02-CrashFingerprint
 *
 * WHY: Group crashes by fingerprint, not raw stack noise.
 * WORKED EXAMPLE: same exception+topFrame → same key
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab14_02_CrashFingerprint {

    fun crashFingerprint(exception: String, topFrame: String): String =
        exception.trim() + "@" + topFrame.substringBefore("(").trim()


    @JvmStatic
    fun main(args: Array<String>) {

        val a = crashFingerprint("NPE", "Foo.bar(Foo.kt:10)")
        val b = crashFingerprint("NPE", "Foo.bar(Foo.kt:99)")
        Assert.eq(a, b)
        Assert.isTrue(a != crashFingerprint("IOE", "Foo.bar(Foo.kt:10)"), "diff type")

        Assert.ok("lab14_02_crashfingerprint")
    }
}
