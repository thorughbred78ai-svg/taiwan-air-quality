# Telegram 範例 / Telegram example

查詢與門檻推播範例，未預先連接 Telegram；以自己的 BotFather token 啟動驗證。
Query/push example, not pre-connected; run with your own BotFather token.

```bash
export TELEGRAM_BOT_TOKEN=你的token
export TELEGRAM_ALLOWED_CHAT_IDS=123456  # whitelist; unauthorized only /id
python3 telegram/bot.py --dry-run        # test against local API
python3 telegram/bot.py
python3 telegram/test_bot.py             # unit tests
```

指令 / Commands: `/aqi [縣市]` `/worst` `/subscribe <縣市> <門檻>` `/id`
訂閱推播：縣市最高 AQI 向上跨越門檻時通知，去重、訂閱時建立基準不補送舊狀態；
無金鑰／抓取失敗為無法判讀，不推播為安全也不誤報警示。
Push: notify on upward threshold crossing of county max AQI, deduped, baseline
at subscribe; unknown data never pushes as safe or as an alert.
歷線/指標請查 REST `/api/timeseries`、`/api/indicators`（無金鑰/無快照為
cannot_judge）；Time series / indicators: see REST `/api/timeseries` and
`/api/indicators` (cannot_judge without a key/snapshots).
