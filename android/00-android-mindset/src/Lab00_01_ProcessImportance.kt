package lab00

import mastercoder.Assert

/**
 * Lab00-01-ProcessImportance
 *
 * WHY: Wrong importance model → process killed mid-work.
 * WORKED EXAMPLE: rank(foreground)>rank(cached)
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab00_01_ProcessImportance {

    enum class Importance { FOREGROUND, VISIBLE, SERVICE, CACHED, EMPTY }

    fun rank(i: Importance): Int = when (i) {
        Importance.FOREGROUND -> 5
        Importance.VISIBLE -> 4
        Importance.SERVICE -> 3
        Importance.CACHED -> 2
        Importance.EMPTY -> 1
    }

    fun likelierToBeKilled(a: Importance, b: Importance): Importance =
        if (rank(a) <= rank(b)) a else b


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq(5, rank(Importance.FOREGROUND))
        Assert.eq(Importance.CACHED, likelierToBeKilled(Importance.CACHED, Importance.FOREGROUND))
        Assert.isTrue(rank(Importance.FOREGROUND) > rank(Importance.SERVICE), "fg>service")

        Assert.ok("lab00_01_processimportance")
    }
}
