package lab10

import mastercoder.Assert

/**
 * Lab10-01-PermissionGate
 *
 * WHY: Feature entry must gate on granted permissions.
 * WORKED EXAMPLE: camera denied → blocked
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab10_01_PermissionGate {

    enum class Perm { CAMERA, LOCATION, NOTIFICATIONS }

    class PermissionGate(private val granted: Set<Perm>) {
        fun allow(required: Set<Perm>): Boolean = granted.containsAll(required)
        fun missing(required: Set<Perm>): Set<Perm> = required - granted
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val g = PermissionGate(setOf(Perm.NOTIFICATIONS))
        Assert.isTrue(!g.allow(setOf(Perm.CAMERA)), "cam")
        Assert.eq(setOf(Perm.CAMERA), g.missing(setOf(Perm.CAMERA, Perm.NOTIFICATIONS)))

        Assert.ok("lab10_01_permissiongate")
    }
}
