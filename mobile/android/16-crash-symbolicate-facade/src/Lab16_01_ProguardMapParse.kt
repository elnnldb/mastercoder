package lab16

import mastercoder.Assert

/**
 * Lab16-01-ProguardMapParse
 *
 * WHY: R8/ProGuard mapping lines rename classes; triage needs a parse sketch.
 * WORKED EXAMPLE: "com.example.Foo -> a.b.c:" → obfuscated "a.b.c"
 * HARD MODE: Wipe; rebuild blind.
 * FIDELITY: Host façade — not full ProGuard/R8 retrace.
 */
object Lab16_01_ProguardMapParse {

    data class ClassMapping(val original: String, val obfuscated: String)

    /** Parse a class mapping line like `com.example.Foo -> a.b.c:` */
    fun parseClassLine(line: String): ClassMapping? {
        val trimmed = line.trim()
        if (trimmed.startsWith("#") || trimmed.isEmpty()) return null
        if (!trimmed.contains("->")) return null
        // Method lines are indented; class lines are not.
        if (line.firstOrNull()?.isWhitespace() == true) return null
        val parts = trimmed.removeSuffix(":").split("->").map { it.trim() }
        if (parts.size != 2) return null
        if (parts[0].isEmpty() || parts[1].isEmpty()) return null
        return ClassMapping(original = parts[0], obfuscated = parts[1])
    }

    fun indexByObfuscated(lines: List<String>): Map<String, String> {
        val out = linkedMapOf<String, String>()
        for (line in lines) {
            val m = parseClassLine(line) ?: continue
            out[m.obfuscated] = m.original
        }
        return out
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val m = parseClassLine("com.example.Foo -> a.b.c:")
        Assert.eq(m?.original, "com.example.Foo")
        Assert.eq(m?.obfuscated, "a.b.c")
        Assert.isTrue(parseClassLine("    void bar() -> d") == null, "method line")
        Assert.isTrue(parseClassLine("# comment") == null, "comment")

        val idx = indexByObfuscated(
            listOf(
                "com.example.Foo -> a.b.c:",
                "com.example.Bar -> a.b.d:",
            )
        )
        Assert.eq(idx["a.b.c"], "com.example.Foo")
        Assert.eq(idx["a.b.d"], "com.example.Bar")

        Assert.ok("lab16_01_proguardmapparse")
    }
}
