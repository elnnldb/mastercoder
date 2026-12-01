from lab_10_01_rotation_window import Keyring
from lab_10_02_revoke_dual_verify import mac, revoke_previous, verify_with_keyring


def test_dual_then_revoke():
    kr = Keyring(current=b"k2", previous=b"k1")
    tag = mac(b"k1", b"m")
    assert verify_with_keyring(kr, b"m", tag)
    revoke_previous(kr)
    assert not verify_with_keyring(kr, b"m", tag)
