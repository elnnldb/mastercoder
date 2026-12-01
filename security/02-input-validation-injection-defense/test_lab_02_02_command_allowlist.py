import pytest
from lab_02_02_command_allowlist import build_resize_argv, CommandDefenseError

def test_ok_argv():
    a = build_resize_argv("convert", "100x100", "/tmp/a.png", "/tmp/b.png")
    assert a.argv == ("convert", "/tmp/a.png", "-resize", "100x100", "/tmp/b.png")

def test_reject_binary():
    with pytest.raises(CommandDefenseError):
        build_resize_argv("bash", "100x100", "/tmp/a.png", "/tmp/b.png")

def test_reject_metachar_path():
    with pytest.raises(CommandDefenseError):
        build_resize_argv("convert", "100x100", "/tmp/a.png;rm", "/tmp/b.png")
