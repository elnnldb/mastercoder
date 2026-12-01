package lab15

import mastercoder.Assert

/**
 * Lab15-02-StagedRollout
 *
 * WHY: Staged rollout percentages halt bad releases early.
 * WORKED EXAMPLE: halt if crashRate > threshold at 10%
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab15_02_StagedRollout {

    data class Rollout(val percent: Int, val crashRate: Double)

    fun shouldHalt(r: Rollout, maxCrashRate: Double = 0.02): Boolean =
        r.percent in 1..99 && r.crashRate > maxCrashRate

    fun nextStage(percent: Int): Int = when {
        percent < 10 -> 10
        percent < 50 -> 50
        percent < 100 -> 100
        else -> 100
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.isTrue(shouldHalt(Rollout(10, 0.05)), "halt")
        Assert.isTrue(!shouldHalt(Rollout(10, 0.01)), "ok")
        Assert.eq(50, nextStage(10))

        Assert.ok("lab15_02_stagedrollout")
    }
}
