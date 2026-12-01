package lab06

import mastercoder.Assert

/**
 * Lab06-01-HttpClientFake
 *
 * WHY: OkHttp is an impl detail — test against HttpClient interface.
 * WORKED EXAMPLE: fake GET /ping → pong
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab06_01_HttpClientFake {

    data class HttpRequest(val method: String, val path: String)
    data class HttpResponse(val status: Int, val body: String)

    interface HttpClient {
        fun execute(req: HttpRequest): HttpResponse
    }

    class FakeHttpClient(private val stubs: Map<String, HttpResponse>) : HttpClient {
        override fun execute(req: HttpRequest): HttpResponse {
            val key = "${req.method} ${req.path}"
            return stubs[key] ?: HttpResponse(404, "missing")
        }
    }

    class Api(private val client: HttpClient) {
        fun ping(): String {
            val r = client.execute(HttpRequest("GET", "/ping"))
            require(r.status in 200..299) { "bad status" }
            return r.body
        }
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val api = Api(FakeHttpClient(mapOf("GET /ping" to HttpResponse(200, "pong"))))
        Assert.eq("pong", api.ping())
        Assert.fails<IllegalArgumentException> {
            Api(FakeHttpClient(emptyMap())).ping()
        }

        Assert.ok("lab06_01_httpclientfake")
    }
}
