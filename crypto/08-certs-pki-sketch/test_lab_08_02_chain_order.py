from lab_08_02_chain_order import CertName, chain_ok


def test_good_chain():
    chain = [
        CertName("leaf", "int"),
        CertName("int", "root"),
    ]
    assert chain_ok(chain, "root")


def test_bad_order():
    chain = [
        CertName("int", "root"),
        CertName("leaf", "int"),
    ]
    assert not chain_ok(chain, "root")
