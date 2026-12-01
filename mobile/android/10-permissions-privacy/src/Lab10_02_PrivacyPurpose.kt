package lab10

import mastercoder.Assert

/**
 * Lab10-02-PrivacyPurpose
 *
 * WHY: Play declarations need purpose strings tied to data types.
 * WORKED EXAMPLE: location → app_functionality
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab10_02_PrivacyPurpose {

    data class PrivacyEntry(val dataType: String, val purpose: String)

    fun purposeFor(dataType: String): String = when (dataType) {
        "location" -> "app_functionality"
        "email" -> "account_management"
        "ads_id" -> "advertising"
        else -> "analytics"
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq("app_functionality", purposeFor("location"))
        Assert.eq(PrivacyEntry("email", purposeFor("email")), PrivacyEntry("email", "account_management"))

        Assert.ok("lab10_02_privacypurpose")
    }
}
