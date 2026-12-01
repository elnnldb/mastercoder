package lab01

import mastercoder.Assert

/**
 * Lab01-02-FragmentBackstack
 *
 * WHY: Back stack mismanagement loses state on config change.
 * WORKED EXAMPLE: push A,B; pop → A
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab01_02_FragmentBackstack {

    class FragmentBackStack {
        private val stack = ArrayDeque<String>()
        fun replace(tag: String, addToBackStack: Boolean) {
            if (addToBackStack && stack.isNotEmpty()) {
                /* previous kept */
            }
            if (!addToBackStack) stack.clear()
            stack.addLast(tag)
        }
        fun pop(): String? = if (stack.size > 1) { stack.removeLast(); stack.last() } else null
        fun current(): String? = stack.lastOrNull()
        fun depth(): Int = stack.size
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val bs = FragmentBackStack()
        bs.replace("A", addToBackStack = false)
        bs.replace("B", addToBackStack = true)
        Assert.eq("B", bs.current())
        Assert.eq("A", bs.pop())
        Assert.eq(1, bs.depth())

        Assert.ok("lab01_02_fragmentbackstack")
    }
}
