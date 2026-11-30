package lab13

import mastercoder.Assert
import java.nio.file.Path

/**
 * Lab 13-01 — path jail
 *
 * WHY: ../ escapes.
 * WORKED EXAMPLE: ok under root; ../ rejected.
 * HARD MODE: Wipe; rebuild blind.
 */
fun resolveUnder(root: Path, userRelative: String): Path {
    val base = root.toAbsolutePath().normalize()
    val resolved = base.resolve(userRelative).normalize()
    if (!resolved.startsWith(base)) {
        throw SecurityException("path escapes root: $userRelative")
    }
    return resolved
}

object Lab13_01_PathJail {
    @JvmStatic
    fun main(args: Array<String>) {
        val root = Path.of("/app/data")
        Assert.eq(Path.of("/app/data/x.txt"), resolveUnder(root, "x.txt"))
        Assert.fails<SecurityException> { resolveUnder(root, "../secret") }
        Assert.ok("lab_13_01")
    }
}
