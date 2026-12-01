package lab09

import mastercoder.Assert

/**
 * Lab09-02-ChannelRouting
 *
 * WHY: Notification channels route importance; wrong channel → silent UX.
 * WORKED EXAMPLE: type=chat → channel chat_messages
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab09_02_ChannelRouting {

    fun channelFor(type: String?): String = when (type) {
        "chat" -> "chat_messages"
        "promo" -> "marketing"
        else -> "default"
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq("chat_messages", channelFor("chat"))
        Assert.eq("marketing", channelFor("promo"))
        Assert.eq("default", channelFor(null))

        Assert.ok("lab09_02_channelrouting")
    }
}
