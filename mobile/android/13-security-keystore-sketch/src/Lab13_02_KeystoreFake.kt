package lab13

import mastercoder.Assert

/**
 * Lab13-02-KeystoreFake
 *
 * WHY: AndroidKeyStore is device-bound; tests use a fake seal/unseal.
 * WORKED EXAMPLE: seal/unseal round-trip
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab13_02_KeystoreFake {

    interface SecureStore {
        fun seal(alias: String, plain: ByteArray): ByteArray
        fun unseal(alias: String, blob: ByteArray): ByteArray
    }

    class FakeKeystore : SecureStore {
        private val keys = mutableMapOf<String, Byte>()
        override fun seal(alias: String, plain: ByteArray): ByteArray {
            val k = keys.getOrPut(alias) { 0x5A }
            return plain.map { (it.toInt() xor k.toInt()).toByte() }.toByteArray()
        }
        override fun unseal(alias: String, blob: ByteArray): ByteArray = seal(alias, blob)
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val ks = FakeKeystore()
        val plain = "secret".toByteArray()
        val blob = ks.seal("tok", plain)
        Assert.isTrue(!blob.contentEquals(plain), "not plaintext")
        Assert.isTrue(ks.unseal("tok", blob).contentEquals(plain), "roundtrip")

        Assert.ok("lab13_02_keystorefake")
    }
}
