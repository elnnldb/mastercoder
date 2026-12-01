import pytest
from lab_18_01_typed_env_schema import AppConfig, ConfigError, load_config


def test_load_ok():
    cfg = load_config(
        {
            "APP_HOST": "0.0.0.0",
            "APP_PORT": "8080",
            "APP_DEBUG": "true",
            "APP_LOG_LEVEL": "debug",
        }
    )
    assert cfg == AppConfig(host="0.0.0.0", port=8080, debug=True, log_level="DEBUG")


def test_defaults():
    cfg = load_config({"APP_HOST": "localhost", "APP_PORT": "3000"})
    assert cfg.debug is False
    assert cfg.log_level == "INFO"


def test_fail_fast_collects_errors():
    with pytest.raises(ConfigError) as ei:
        load_config({"APP_PORT": "nope", "APP_LOG_LEVEL": "VERBOSE"})
    errs = ei.value.errors
    assert any("APP_HOST" in e for e in errs)
    assert any("APP_PORT" in e for e in errs)
    assert any("APP_LOG_LEVEL" in e for e in errs)
