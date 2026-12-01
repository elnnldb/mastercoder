from lab_01_02_provisioning_claim import Provisioner


def test_claim_once():
    p = Provisioner()
    assert p.claim("d1", "claim:abc", "t1")
    assert not p.claim("d1", "claim:abc", "t2")
    assert p.registry["d1"] == "t1"
