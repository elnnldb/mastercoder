package lab08

import mastercoder.Assert

/**
 * Lab08-01-WorkRequest
 *
 * WHY: WorkManager requests are data; enqueue is a side effect.
 * WORKED EXAMPLE: unique work replaces prior by name
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab08_01_WorkRequest {

    data class WorkRequest(val name: String, val payload: String)

    class WorkScheduler {
        private val unique = LinkedHashMap<String, WorkRequest>()
        fun enqueueUnique(req: WorkRequest) { unique[req.name] = req }
        fun get(name: String): WorkRequest? = unique[name]
        fun pending(): List<WorkRequest> = unique.values.toList()
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val s = WorkScheduler()
        s.enqueueUnique(WorkRequest("sync", "a"))
        s.enqueueUnique(WorkRequest("sync", "b"))
        Assert.eq(1, s.pending().size)
        Assert.eq("b", s.get("sync")!!.payload)

        Assert.ok("lab08_01_workrequest")
    }
}
