#!/usr/bin/env python3
"""Telegram example for taiwan-air-quality (not pre-connected).

Creator: HHHuang. License: MIT.

Query MOENV AQI via the local service and push when a subscribed county
crosses an AQI threshold. Token comes from the environment only; never
commit it or paste it into chat.

  export TELEGRAM_BOT_TOKEN=...            # your BotFather token
  export TELEGRAM_ALLOWED_CHAT_IDS=123456  # whitelist; unauthorized only /id
  python3 telegram/bot.py --dry-run        # test against local API, no Telegram
  python3 telegram/bot.py

Commands: /aqi [county] /worst /subscribe <county> <threshold> /id
Push: notify when a subscribed county max AQI crosses the threshold upward,
deduped; baseline is set at subscribe time (no backfill of old states).
Unknown (no key / fetch failure) is reported as unknown, never as safe.
"""
import json
import os
import sys
import time
import urllib.request

API = os.environ.get("AIR_QUALITY_API", "http://127.0.0.1:8928")
STATE_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".state.json")


def fetch_json(path):
    with urllib.request.urlopen(API + path, timeout=20) as r:
        return json.load(r)


def format_aqi(data, county=None):
    if data.get("status") != "ok":
        return "無法判讀（無金鑰或抓取失敗），不代表空氣品質良好或安全。"
    rows = data.get("counties", [])
    if county:
        rows = [c for c in rows if c["county"] == county]
        if not rows:
            return f"找不到縣市：{county}（無法判讀）"
    lines = [f"AQI 縣市彙總（{data.get('publish_time') or '時間未知'}）"]
    for c in rows[:22]:
        lines.append(
            f"{c['county']}: 最高 {c['max_aqi'] if c['max_aqi'] is not None else '無法判讀'}"
            f"（{c['grade']}，最差測站 {c.get('worst_station') or '-'}）"
        )
    return "\n".join(lines)


def format_worst(data):
    w = data.get("worst_station")
    if data.get("status") != "ok" or not w:
        return "無法判讀（無金鑰或抓取失敗），不代表空氣品質良好或安全。"
    return f"目前最差測站：{w['county']} {w['site_name']} AQI {w['aqi']}（{w['grade']}）"


def crossed(prev, now, threshold):
    """True only on an upward crossing; unknown on either side never fires."""
    if prev is None or now is None:
        return False
    return prev < threshold <= now


def load_state():
    try:
        with open(STATE_PATH, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {"subs": {}, "last": {}}


def save_state(state):
    with open(STATE_PATH, "w", encoding="utf-8") as f:
        json.dump(state, f, ensure_ascii=False)


def tg(token, method, payload):
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/{method}",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def main():
    if "--dry-run" in sys.argv:
        data = fetch_json("/api/aqi")
        print(format_aqi(data))
        print(format_worst(data))
        return
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    allowed = {x.strip() for x in os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "").split(",") if x.strip()}
    if not token:
        sys.exit("TELEGRAM_BOT_TOKEN not set (env only, never commit)")
    state = load_state()
    offset = 0
    last_check = 0
    while True:
        try:
            updates = tg(token, "getUpdates", {"offset": offset, "timeout": 25}).get("result", [])
        except Exception as e:  # keep polling; never log the token
            print(f"getUpdates failed: {type(e).__name__}", file=sys.stderr)
            time.sleep(5)
            continue
        for u in updates:
            offset = u["update_id"] + 1
            msg = u.get("message") or {}
            chat_id = str((msg.get("chat") or {}).get("id", ""))
            text = (msg.get("text") or "").strip()
            if text == "/id":
                tg(token, "sendMessage", {"chat_id": chat_id, "text": f"chat id: {chat_id}"})
                continue
            if chat_id not in allowed:
                continue
            parts = text.split()
            reply = None
            if parts[:1] == ["/aqi"]:
                reply = format_aqi(fetch_json("/api/aqi"), parts[1] if len(parts) > 1 else None)
            elif parts[:1] == ["/worst"]:
                reply = format_worst(fetch_json("/api/aqi"))
            elif parts[:1] == ["/subscribe"] and len(parts) == 3 and parts[2].isdigit():
                county, threshold = parts[1], int(parts[2])
                state["subs"].setdefault(chat_id, []).append(
                    {"county": county, "threshold": threshold})
                # baseline at subscribe: record current value, no backfill push
                data = fetch_json("/api/aqi")
                cur = next((c["max_aqi"] for c in data.get("counties", [])
                            if c["county"] == county), None)
                state["last"][f"{chat_id}:{county}:{threshold}"] = cur
                save_state(state)
                reply = f"已訂閱 {county} AQI >= {threshold}（基準已建立，不補送舊狀態）"
            if reply:
                tg(token, "sendMessage", {"chat_id": chat_id, "text": reply})
        if time.time() - last_check >= 600 and state["subs"]:
            last_check = time.time()
            try:
                data = fetch_json("/api/aqi")
            except Exception:
                continue
            if data.get("status") != "ok":
                continue  # unknown never pushes as safe or as alert
            by_county = {c["county"]: c["max_aqi"] for c in data.get("counties", [])}
            for chat_id, subs in state["subs"].items():
                for s in subs:
                    key = f"{chat_id}:{s['county']}:{s['threshold']}"
                    now = by_county.get(s["county"])
                    if crossed(state["last"].get(key), now, s["threshold"]):
                        tg(token, "sendMessage", {
                            "chat_id": chat_id,
                            "text": f"空氣品質警示：{s['county']} 最高 AQI {now}"
                                    f" 已達門檻 {s['threshold']}",
                        })
                    if now is not None:
                        state["last"][key] = now
            save_state(state)


if __name__ == "__main__":
    main()
