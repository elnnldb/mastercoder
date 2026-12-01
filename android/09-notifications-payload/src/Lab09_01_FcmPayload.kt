package lab09

import mastercoder.Assert

/**
 * Lab09-01-FcmPayload
 *
 * WHY: FCM data/notification maps must parse safely.
 * WORKED EXAMPLE: type+id extracted
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab09_01_FcmPayload {

    data class FcmPayload(val title: String?, val type: String?, val itemId: String?)

    fun parseFcm(data: Map<String, String>): FcmPayload = FcmPayload(
        title = data["title"] ?: data["notification_title"],
        type = data["type"],
        itemId = data["itemId"],
    )


    @JvmStatic
    fun main(args: Array<String>) {

        val p = parseFcm(mapOf("title" to "Hi", "type" to "item", "itemId" to "9"))
        Assert.eq("Hi", p.title)
        Assert.eq("item", p.type)
        Assert.eq("9", p.itemId)

        Assert.ok("lab09_01_fcmpayload")
    }
}
