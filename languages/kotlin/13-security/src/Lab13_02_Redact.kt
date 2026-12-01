package lab13

import mastercoder.Assert

/**
 * Lab 13-02 — redact secrets
 *
 * WHY: Tokens in logs leak via drains.
 * WORKED EXAMPLE: password/authorization → ***.
 * HARD MODE: Wipe; rebuild blind.
 */
fun redact(fields: Map<String, String>): Map<String, String> {
    fun sensitive(key: String): Boolean {
        val k = key.lowercase()
        return listOf("password", "token", "authorization", "secret").any { it in k }
    }
    return fields.mapValues { (k, v) -> if (sensitive(k)) "***" else v }
}

object Lab13_02_Redact {
    @JvmStatic
    fun main(args: Array<String>) {
        val out = redact(
            mapOf(
                "user" to "ada",
                "password" to "hunter2",
                "Authorization" to "Bearer abc",
            ),
        )
        Assert.eq("ada", out["user"])
        Assert.eq("***", out["password"])
        Assert.eq("***", out["Authorization"])
        Assert.ok("lab_13_02")
    }
}
