package lab00

import mastercoder.Assert

/**
 * Lab00-02-TaskAffinity
 *
 * WHY: Task affinity controls which stack an Activity joins.
 * WORKED EXAMPLE: affinity('com.app.alt') groups separately from default.
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab00_02_TaskAffinity {

    data class Task(val affinity: String, val activities: MutableList<String> = mutableListOf())

    class TaskManager(private val defaultAffinity: String = "com.app") {
        private val tasks = mutableListOf<Task>()

        fun start(activity: String, affinity: String? = null): Task {
            val aff = affinity ?: defaultAffinity
            val task = tasks.find { it.affinity == aff } ?: Task(aff).also { tasks += it }
            task.activities += activity
            return task
        }

        fun tasksFor(affinity: String): List<String> =
            tasks.find { it.affinity == affinity }?.activities?.toList() ?: emptyList()
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val tm = TaskManager()
        tm.start("Main")
        tm.start("Alt", affinity = "com.app.alt")
        tm.start("Alt2", affinity = "com.app.alt")
        Assert.eq(listOf("Main"), tm.tasksFor("com.app"))
        Assert.eq(listOf("Alt", "Alt2"), tm.tasksFor("com.app.alt"))

        Assert.ok("lab00_02_taskaffinity")
    }
}
