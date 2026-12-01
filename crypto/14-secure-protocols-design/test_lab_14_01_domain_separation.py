from lab_14_01_domain_separation import domain_mac


def test_domains_differ():
    k, m = b"key", b"payload"
    assert domain_mac(k, "login", m) != domain_mac(k, "reset", m)
