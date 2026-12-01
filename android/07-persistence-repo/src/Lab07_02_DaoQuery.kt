package lab07

import mastercoder.Assert

/**
 * Lab07-02-DaoQuery
 *
 * WHY: DAO query sketches: filter + order without Room codegen.
 * WORKED EXAMPLE: search q=hi returns matching
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab07_02_DaoQuery {
    data class Note(val id: String, val body: String)

    fun queryNotes(notes: List<Note>, q: String): List<Note> =
        notes.filter { it.body.contains(q, ignoreCase = true) }
            .sortedBy { it.id }


    @JvmStatic
    fun main(args: Array<String>) {

        val notes = listOf(Note("2", "Hi"), Note("1", "Hello"), Note("3", "bye"))
        Assert.eq(listOf("1", "2"), queryNotes(notes, "h").map { it.id })

        Assert.ok("lab07_02_daoquery")
    }
}
