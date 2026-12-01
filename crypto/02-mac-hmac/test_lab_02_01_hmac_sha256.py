from lab_02_01_hmac_sha256 import hmac_sha256


def test_rfc4231_case1():
    key = b"\x0b" * 20
    msg = b"Hi There"
    assert hmac_sha256(key, msg).hex() == (
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    )
