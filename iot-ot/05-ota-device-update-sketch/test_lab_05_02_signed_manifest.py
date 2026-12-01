from lab_05_02_signed_manifest import manifest_tag, verify_manifest


def test_manifest():
    body, secret = b"fw:1.2", b"s3cret"
    tag = manifest_tag(body, secret)
    assert verify_manifest(body, secret, tag)
    assert not verify_manifest(body, secret, "deadbeef")
