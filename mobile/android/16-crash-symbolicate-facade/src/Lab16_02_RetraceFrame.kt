package lab16

import mastercoder.Assert

/**
 * Lab16-02-RetraceFrame
 *
 * WHY: Obfuscated stack frames must retrace via the mapping index.
 * WORKED EXAMPLE: "a.b.c.doWork" → "com.example.Foo.doWork" when mapped
 * HARD MODE: Wipe; rebuild blind.
 * FIDELITY: Host façade — not full ProGuard/R8 retrace.
 */
object Lab16_02_RetraceFrame {

    /**
     * Frame like `a.b.c.doWork` — replace longest matching obfuscated class prefix.
     */
    fun retrace(frame: String, byObfuscated: Map<String, String>): String {
        val methodSep = frame.lastIndexOf('.')
        if (methodSep <= 0) return frame
        val classPart = frame.substring(0, methodSep)
        val method = frame.substring(methodSep + 1)
        val original = byObfuscated[classPart] ?: return frame
        return "$original.$method"
    }

    fun retraceStack(frames: List<String>, byObfuscated: Map<String, String>): List<String> =
        frames.map { retrace(it, byObfuscated) }


    @JvmStatic
    fun main(args: Array<String>) {

        val idx = mapOf(
            "a.b.c" to "com.example.Foo",
            "x.y.z" to "com.example.Bar",
        )
        Assert.eq(retrace("a.b.c.doWork", idx), "com.example.Foo.doWork")
        Assert.eq(retrace("x.y.z.run", idx), "com.example.Bar.run")
        Assert.eq(retrace("unknown.Clazz.m", idx), "unknown.Clazz.m")

        val stack = retraceStack(listOf("a.b.c.doWork", "unknown.m"), idx)
        Assert.eq(stack, listOf("com.example.Foo.doWork", "unknown.m"))

        Assert.ok("lab16_02_retraceframe")
    }
}
