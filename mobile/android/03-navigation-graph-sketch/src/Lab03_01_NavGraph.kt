package lab03

import mastercoder.Assert

/**
 * Lab03-01-NavGraph
 *
 * WHY: Nav graphs declare destinations and edges — test without Compose NavHost.
 * WORKED EXAMPLE: navigate home→detail; popBack
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab03_01_NavGraph {

    data class NavGraph(val start: String, val edges: Map<String, Set<String>>) {
        fun canGo(from: String, to: String): Boolean = edges[from]?.contains(to) == true
    }

    class NavController(private val graph: NavGraph) {
        private val stack = ArrayDeque<String>().also { it.add(graph.start) }
        val current: String get() = stack.last()
        fun navigate(to: String): Boolean {
            if (!graph.canGo(current, to)) return false
            stack.addLast(to)
            return true
        }
        fun popBack(): Boolean {
            if (stack.size <= 1) return false
            stack.removeLast()
            return true
        }
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val g = NavGraph("home", mapOf("home" to setOf("detail", "settings"), "detail" to setOf("home")))
        val nav = NavController(g)
        Assert.isTrue(nav.navigate("detail"), "to detail")
        Assert.eq("detail", nav.current)
        Assert.isTrue(nav.popBack(), "pop")
        Assert.eq("home", nav.current)
        Assert.isTrue(!nav.navigate("nope"), "illegal")

        Assert.ok("lab03_01_navgraph")
    }
}
