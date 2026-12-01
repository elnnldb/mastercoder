package lab02

import mastercoder.Assert

/**
 * Lab02-02-DerivedState
 *
 * WHY: Derived values must recompute from source of truth.
 * WORKED EXAMPLE: items.filter → visibleCount
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab02_02_DerivedState {

    data class UiState(val items: List<String>, val query: String) {
        val visible: List<String>
            get() = if (query.isBlank()) items else items.filter { it.contains(query, ignoreCase = true) }
        val visibleCount: Int get() = visible.size
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val s = UiState(listOf("Ada", "Grace", "Alan"), "a")
        Assert.eq(3, s.visibleCount) // Ada, Grace, Alan all contain 'a'
        Assert.eq(1, UiState(listOf("Ada", "Grace"), "gr").visibleCount)

        Assert.ok("lab02_02_derivedstate")
    }
}
