package lab13

import mastercoder.Assert

/**
 * Lab13-01-IntegritySignals
 *
 * WHY: Play Integrity / SafetyNet signals are advisory risk inputs (defensive).
 * WORKED EXAMPLE: MEETS_DEVICE_INTEGRITY → low risk
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab13_01_IntegritySignals {

    enum class IntegrityVerdict { MEETS_DEVICE_INTEGRITY, MEETS_BASIC, NONE }

    fun riskFrom(v: IntegrityVerdict): String = when (v) {
        IntegrityVerdict.MEETS_DEVICE_INTEGRITY -> "low"
        IntegrityVerdict.MEETS_BASIC -> "medium"
        IntegrityVerdict.NONE -> "high"
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq("low", riskFrom(IntegrityVerdict.MEETS_DEVICE_INTEGRITY))
        Assert.eq("high", riskFrom(IntegrityVerdict.NONE))

        Assert.ok("lab13_01_integritysignals")
    }
}
