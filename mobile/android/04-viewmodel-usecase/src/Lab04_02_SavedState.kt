package lab04

import mastercoder.Assert

/**
 * Lab04-02-SavedState
 *
 * WHY: Process death restores UI from a key-value saved state handle sketch.
 * WORKED EXAMPLE: write/read query key
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab04_02_SavedState {

    class SavedStateHandle(private val map: MutableMap<String, String> = mutableMapOf()) {
        fun set(key: String, value: String) { map[key] = value }
        fun get(key: String): String? = map[key]
    }

    class SearchViewModel(private val saved: SavedStateHandle) {
        var query: String
            get() = saved.get("query") ?: ""
            set(v) { saved.set("query", v) }
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val handle = SavedStateHandle()
        val vm = SearchViewModel(handle)
        vm.query = "kotlin"
        val restored = SearchViewModel(handle)
        Assert.eq("kotlin", restored.query)

        Assert.ok("lab04_02_savedstate")
    }
}
