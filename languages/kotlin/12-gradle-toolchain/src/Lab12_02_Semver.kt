package lab12

import mastercoder.Assert

/**
 * Lab 12-02 — semver bump
 *
 * WHY: Libraries need explicit bump rules.
 * WORKED EXAMPLE: major/minor/patch.
 * HARD MODE: Wipe; rebuild blind.
 */
fun bump(major: Int, minor: Int, patch: Int, kind: String): String =
    when (kind) {
        "major" -> "${major + 1}.0.0"
        "minor" -> "$major.${minor + 1}.0"
        "patch" -> "$major.$minor.${patch + 1}"
        else -> throw IllegalArgumentException(kind)
    }

object Lab12_02_Semver {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq("2.0.0", bump(1, 2, 3, "major"))
        Assert.eq("1.3.0", bump(1, 2, 3, "minor"))
        Assert.eq("1.2.4", bump(1, 2, 3, "patch"))
        Assert.ok("lab_12_02")
    }
}
