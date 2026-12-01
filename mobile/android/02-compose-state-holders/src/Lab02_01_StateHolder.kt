package lab02

import mastercoder.Assert

/**
 * Lab02-01-StateHolder
 *
 * WHY: Compose State must live in testable holders, not only @Composable.
 * WORKED EXAMPLE: send(Inc) bumps count
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab02_01_StateHolder {

    sealed interface Intent { data object Inc : Intent; data object Dec : Intent; data object Reset : Intent }

    class CounterHolder(initial: Int = 0) {
        var count: Int = initial
            private set
        fun send(i: Intent) {
            count = when (i) {
                Intent.Inc -> count + 1
                Intent.Dec -> count - 1
                Intent.Reset -> 0
            }
        }
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val h = CounterHolder()
        h.send(Intent.Inc); h.send(Intent.Inc); h.send(Intent.Dec)
        Assert.eq(1, h.count)
        h.send(Intent.Reset)
        Assert.eq(0, h.count)

        Assert.ok("lab02_01_stateholder")
    }
}
