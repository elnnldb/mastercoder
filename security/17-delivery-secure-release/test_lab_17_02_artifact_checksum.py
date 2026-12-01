from lab_17_02_artifact_checksum import Artifact, sha256_hex, verify_artifact

def test_verify():
    data = b"release-bytes"
    digest = sha256_hex(data)
    assert verify_artifact(Artifact("app.tar", data, digest))
    assert not verify_artifact(Artifact("app.tar", data, "0" * 64))
