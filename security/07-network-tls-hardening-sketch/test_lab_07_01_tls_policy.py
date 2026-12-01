from lab_07_01_tls_policy import tls_acceptable

def test_reject_old():
    assert not tls_acceptable("TLS1.0", "TLS_AES_128_GCM_SHA256")

def test_accept_modern():
    assert tls_acceptable("TLS1.3", "TLS_AES_128_GCM_SHA256")
    assert not tls_acceptable("TLS1.2", "RC4-MD5")
