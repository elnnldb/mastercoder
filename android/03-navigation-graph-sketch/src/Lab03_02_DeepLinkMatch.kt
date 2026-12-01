package lab03

import mastercoder.Assert

/**
 * Lab03-02-DeepLinkMatch
 *
 * WHY: Deep links must validate path args before navigation.
 * WORKED EXAMPLE: app://item/7 → Item(7)
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab03_02_DeepLinkMatch {

    sealed interface Dest {
        data object Home : Dest
        data class Item(val id: Int) : Dest
        data object Unknown : Dest
    }

    fun matchDeepLink(uri: String): Dest {
        val re = Regex("""^app://item/(\d+)$""")
        re.matchEntire(uri)?.let { return Dest.Item(it.groupValues[1].toInt()) }
        if (uri == "app://home") return Dest.Home
        return Dest.Unknown
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq(Dest.Item(7), matchDeepLink("app://item/7"))
        Assert.eq(Dest.Home, matchDeepLink("app://home"))
        Assert.eq(Dest.Unknown, matchDeepLink("https://evil"))

        Assert.ok("lab03_02_deeplinkmatch")
    }
}
