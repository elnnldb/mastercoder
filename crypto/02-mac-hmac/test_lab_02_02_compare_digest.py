import hashlib
import hmac

from lab_02_02_compare_digest import verify_hmac


def test_accept_good_tag():
    key, msg = b"k", b"message"
    tag = hmac.new(key, msg, hashlib.sha256).digest()
    assert verify_hmac(key, msg, tag)


def test_reject_bad_and_short():
    key, msg = b"k", b"message"
    tag = hmac.new(key, msg, hashlib.sha256).digest()
    assert not verify_hmac(key, msg, tag[:-1] + b"\x00")
    assert not verify_hmac(key, msg, tag[:8])
