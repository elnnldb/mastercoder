package lab05

import mastercoder.Assert

/**
 * Lab 05-02 — type-safe builder
 *
 * WHY: String-built config is typo-prone; builders encode structure.
 * WORKED EXAMPLE: config { host="h"; port=80 }.url.
 * HARD MODE: Wipe; rebuild blind.
 */
class ServerConfig {
    var host: String = "localhost"
    var port: Int = 8080
    val url: String get() = "http://$host:$port"
}

fun config(block: ServerConfig.() -> Unit): ServerConfig =
    ServerConfig().apply(block)

object Lab05_02_Builder {
    @JvmStatic
    fun main(args: Array<String>) {
        val c = config {
            host = "api"
            port = 80
        }
        Assert.eq("http://api:80", c.url)
        Assert.ok("lab_05_02")
    }
}
