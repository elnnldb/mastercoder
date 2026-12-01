package lab15

import mastercoder.Assert

/**
 * Lab15-01-VersionBundle
 *
 * WHY: versionCode is monotonic; App Bundle is the shipping artifact model.
 * WORKED EXAMPLE: code 12 > 11; bundle packs split list
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab15_01_VersionBundle {

    data class AppVersion(val name: String, val code: Int) {
        fun newerThan(other: AppVersion): Boolean = code > other.code
    }

    data class AppBundleModel(val base: String, val splits: List<String>) {
        fun artifacts(): List<String> = listOf(base) + splits
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.isTrue(AppVersion("1.2", 12).newerThan(AppVersion("1.1", 11)), "code")
        Assert.eq(
            listOf("base.apk", "split_config.arm64.apk"),
            AppBundleModel("base.apk", listOf("split_config.arm64.apk")).artifacts(),
        )

        Assert.ok("lab15_01_versionbundle")
    }
}
