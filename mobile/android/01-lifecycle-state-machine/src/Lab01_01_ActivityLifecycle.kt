package lab01

import mastercoder.Assert

/**
 * Lab01-01-ActivityLifecycle
 *
 * WHY: Illegal lifecycle edges crash or leak (resume without start).
 * WORKED EXAMPLE: create→start→resume→pause→stop→destroy
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab01_01_ActivityLifecycle {

    enum class Phase { DESTROYED, CREATED, STARTED, RESUMED }

    enum class Event { ON_CREATE, ON_START, ON_RESUME, ON_PAUSE, ON_STOP, ON_DESTROY }

    fun apply(phase: Phase, event: Event): Phase? = when (phase to event) {
        Phase.DESTROYED to Event.ON_CREATE -> Phase.CREATED
        Phase.CREATED to Event.ON_START -> Phase.STARTED
        Phase.STARTED to Event.ON_RESUME -> Phase.RESUMED
        Phase.RESUMED to Event.ON_PAUSE -> Phase.STARTED
        Phase.STARTED to Event.ON_STOP -> Phase.CREATED
        Phase.CREATED to Event.ON_DESTROY -> Phase.DESTROYED
        else -> null
    }


    @JvmStatic
    fun main(args: Array<String>) {

        var p = Phase.DESTROYED
        for (e in listOf(Event.ON_CREATE, Event.ON_START, Event.ON_RESUME, Event.ON_PAUSE, Event.ON_STOP, Event.ON_DESTROY)) {
            p = apply(p, e)!!
        }
        Assert.eq(Phase.DESTROYED, p)
        Assert.eq(null, apply(Phase.DESTROYED, Event.ON_RESUME))

        Assert.ok("lab01_01_activitylifecycle")
    }
}
