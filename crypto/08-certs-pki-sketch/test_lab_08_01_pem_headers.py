from lab_08_01_pem_headers import parse_pem


SAMPLE = """
-----BEGIN CERTIFICATE-----
MIIBbjCCAQ
-----END CERTIFICATE-----
-----BEGIN PUBLIC KEY-----
MFwwDQYJ
-----END PUBLIC KEY-----
"""


def test_parse_two_blocks():
    blocks = parse_pem(SAMPLE)
    assert [b.label for b in blocks] == ["CERTIFICATE", "PUBLIC KEY"]
    assert blocks[0].lines[0].startswith("MII")
