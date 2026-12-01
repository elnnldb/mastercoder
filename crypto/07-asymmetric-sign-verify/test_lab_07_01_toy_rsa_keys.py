from lab_07_01_toy_rsa_keys import toy_rsa_keygen


def test_ed_mod_phi():
    kp = toy_rsa_keygen()
    phi = (61 - 1) * (53 - 1)
    assert (kp.e * kp.d) % phi == 1
    assert kp.n == 61 * 53
