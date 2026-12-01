from lab_10_01_rotation_window import Keyring


def test_rotate_keeps_previous():
    kr = Keyring(current=b"k1")
    kr.rotate(b"k2")
    assert kr.seal_key() == b"k2"
    assert kr.verify_keys() == [b"k2", b"k1"]
