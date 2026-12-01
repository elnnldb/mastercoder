from lab_14_01_hil_device_fake import HilDevice


def test_hil():
    d = HilDevice()
    d.set_input("btn", True)
    d.tick()
    assert d.outputs["lamp"] is True
