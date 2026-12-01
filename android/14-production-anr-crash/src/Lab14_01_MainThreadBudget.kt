package lab14

import mastercoder.Assert

/**
 * Lab14-01-MainThreadBudget
 *
 * WHY: ANRs come from main-thread work past budget.
 * WORKED EXAMPLE: work 600ms on 500ms budget → violation
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab14_01_MainThreadBudget {

    fun exceedsMainBudget(workMs: Long, budgetMs: Long = 500): Boolean = workMs > budgetMs

    data class FrameSample(val name: String, val durationMs: Long)

    fun anrSuspects(samples: List<FrameSample>, budgetMs: Long = 500): List<String> =
        samples.filter { exceedsMainBudget(it.durationMs, budgetMs) }.map { it.name }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.isTrue(exceedsMainBudget(600), "over")
        Assert.eq(listOf("db"), anrSuspects(listOf(FrameSample("ui", 16), FrameSample("db", 900))))

        Assert.ok("lab14_01_mainthreadbudget")
    }
}
