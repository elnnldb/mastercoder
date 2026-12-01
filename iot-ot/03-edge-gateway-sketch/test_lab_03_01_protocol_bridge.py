from lab_03_01_protocol_bridge import bridge_south_to_mqtt


def test_bridge():
    out = bridge_south_to_mqtt({"temp": 21.5, "rpm": 100}, "plant1")
    assert out[0][0] == "plant1/metrics/rpm"
    assert out[1][1]["value"] == 21.5
