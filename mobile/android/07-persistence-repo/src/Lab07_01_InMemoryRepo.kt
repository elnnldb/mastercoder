package lab07

import mastercoder.Assert

/**
 * Lab07-01-InMemoryRepo
 *
 * WHY: Room is SQLite; host tests use an in-memory repository.
 * WORKED EXAMPLE: insert/getById
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab07_01_InMemoryRepo {

    data class Note(val id: String, val body: String)

    interface NoteRepo {
        fun upsert(n: Note)
        fun get(id: String): Note?
        fun all(): List<Note>
    }

    class InMemoryNoteRepo : NoteRepo {
        private val map = LinkedHashMap<String, Note>()
        override fun upsert(n: Note) { map[n.id] = n }
        override fun get(id: String): Note? = map[id]
        override fun all(): List<Note> = map.values.toList()
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val r = InMemoryNoteRepo()
        r.upsert(Note("1", "hi"))
        Assert.eq("hi", r.get("1")!!.body)
        Assert.eq(1, r.all().size)

        Assert.ok("lab07_01_inmemoryrepo")
    }
}
