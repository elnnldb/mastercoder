package lab06

import mastercoder.Assert

/**
 * Lab06-02-ErrorMapping
 *
 * WHY: Map HTTP codes to domain errors once at the boundary.
 * WORKED EXAMPLE: 404→NotFound; 503→Unavailable
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab06_02_ErrorMapping {

    sealed interface ApiError {
        data object NotFound : ApiError
        data object Unauthorized : ApiError
        data object Unavailable : ApiError
        data class Other(val code: Int) : ApiError
    }

    fun mapError(code: Int): ApiError = when (code) {
        404 -> ApiError.NotFound
        401, 403 -> ApiError.Unauthorized
        in 500..599 -> ApiError.Unavailable
        else -> ApiError.Other(code)
    }


    @JvmStatic
    fun main(args: Array<String>) {

        Assert.eq(ApiError.NotFound, mapError(404))
        Assert.eq(ApiError.Unavailable, mapError(503))
        Assert.eq(ApiError.Unauthorized, mapError(401))

        Assert.ok("lab06_02_errormapping")
    }
}
