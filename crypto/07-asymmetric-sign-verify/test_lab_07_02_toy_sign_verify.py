from lab_07_01_toy_rsa_keys import toy_rsa_keygen
from lab_07_02_toy_sign_verify import toy_sign, toy_verify


def test_sign_verify():
    kp = toy_rsa_keygen()
    msg = b"manifest-v1"
    sig = toy_sign(kp, msg)
    assert toy_verify(kp, msg, sig)
    assert not toy_verify(kp, b"manifest-v2", sig)
