package lab14

import mastercoder.Assert

/**
 * Lab 14-01 — minimal API
 *
 * WHY: Accidental public types become contracts forever.
 * WORKED EXAMPLE: Stats.of(1,2,3).mean=2.0.
 * HARD MODE: Wipe; rebuild blind.
 */
class Stats private constructor(val mean: Double) {
    companion object {
        fun of(vararg values: Double): Stats {
            require(values.isNotEmpty())
            return Stats(Mean.compute(values))
        }
    }
}

internal object Mean {
    fun compute(values: DoubleArray): Double = values.sum() / values.size
}

object Lab14_01_Api {
    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(2.0, Stats.of(1.0, 2.0, 3.0).mean, 1e-9)
        Assert.fails<IllegalArgumentException> { Stats.of() }
        Assert.ok("lab_14_01")
    }
}
