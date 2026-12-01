from lab_01_01_device_cert_sketch import register, fingerprint


def test_identity():
    d = register("SN-1", "PUBKEY")
    assert d.serial == "SN-1"
    assert d.fingerprint == fingerprint("PUBKEY")
