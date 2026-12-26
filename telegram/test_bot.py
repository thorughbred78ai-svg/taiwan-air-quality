#!/usr/bin/env python3
"""Unit tests for telegram/bot.py pure helpers. Run: python3 telegram/test_bot.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bot import crossed, format_aqi, format_worst  # noqa: E402


def main():
    assert crossed(90, 110, 101) is True
    assert crossed(110, 120, 101) is False   # already above: deduped
    assert crossed(None, 200, 101) is False  # unknown baseline never fires
    assert crossed(90, None, 101) is False   # unknown now never fires
    assert "無法判讀" in format_aqi({"status": "no_key"})
    assert "無法判讀" in format_worst({"status": "upstream_error"})
    ok = {"status": "ok", "publish_time": "2026/12/26 14:00",
          "counties": [{"county": "桃園市", "max_aqi": 42, "grade": "good",
                        "worst_station": "桃園"}],
          "worst_station": {"county": "桃園市", "site_name": "桃園",
                            "aqi": 42, "grade": "good"}}
    assert "桃園市" in format_aqi(ok, "桃園市")
    assert "42" in format_worst(ok)
    print("telegram bot tests OK")


if __name__ == "__main__":
    main()
