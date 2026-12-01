from lab_10_01_sli_slo import SLI, SLO


def test_slo():
    sli = SLI(995, 1000)
    assert abs(sli.ratio - 0.995) < 1e-9
    assert SLO(0.99).met(sli)
    assert not SLO(0.999).met(sli)
