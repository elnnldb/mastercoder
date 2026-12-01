from lab_06_01_io_image import IoImage


def test_io_image():
    img = IoImage(2, 2)
    img.sample_inputs([True, False])
    img.outputs[0] = img.inputs[0]
    assert img.write_outputs() == [True, False]
