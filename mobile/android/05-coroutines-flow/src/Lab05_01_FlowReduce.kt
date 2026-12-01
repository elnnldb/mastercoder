package lab05

import mastercoder.Assert
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.reduce
import kotlinx.coroutines.runBlocking

/**
 * Lab 05-01 — Flow collect / reduce
 *
 * WHY: Cold Flow pipelines must be testable without Android Looper / Dispatchers.Main.
 * WORKED EXAMPLE: flowOf(1..4).reduce(+) = 10 under runBlocking.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab05_01_FlowReduce {

    fun ints(vararg n: Int): Flow<Int> = flow {
        for (v in n) emit(v)
    }

    fun sumFlow(source: Flow<Int>): Int = runBlocking {
        source.reduce { a, b -> a + b }
    }

    @JvmStatic
    fun main(args: Array<String>) {
        Assert.eq(10, sumFlow(ints(1, 2, 3, 4)))
        Assert.eq(6, sumFlow(ints(1, 2, 3)))
        Assert.ok("lab_05_01")
    }
}
