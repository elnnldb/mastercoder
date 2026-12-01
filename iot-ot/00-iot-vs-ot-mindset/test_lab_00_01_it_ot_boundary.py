from lab_00_01_it_ot_boundary import Domain, classify


def test_classify():
    assert classify("plc") is Domain.OT
    assert classify("crm") is Domain.IT
    assert classify("edge_gateway") is Domain.BOUNDARY
