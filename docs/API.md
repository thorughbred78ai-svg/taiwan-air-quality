# API — taiwan-air-quality

Base: `http://127.0.0.1:8928` (no login, localhost only)

| Method | Path | 說明 / Description |
|---|---|---|
| GET | `/` | 雙語 UI / Bilingual UI |
| GET | `/healthz` | 健康檢查 / Health |
| GET | `/api/aqi` | 快取 10 分鐘的測站＋縣市彙總 / Cached stations + county summary |
| POST | `/api/refresh` | 立即向 MOENV 抓取 / Force MOENV fetch |
| GET | `/api/counties` | 縣市彙總 / County summary |
| GET | `/api/grades` | AQI 官方分級與健康建議 / Official bands + health guidance |
| GET | `/api/history` | 本機快照歷史（上限 1000）/ Local snapshot history |
| GET | `/api/uv` | CWA 紫外線（需 `CWA_API_KEY`）/ CWA UV index |
| GET | `/api/subscriptions` | 訂閱規則 demo 與目前狀態 / Demo rules + state |
| POST | `/api/subscriptions` | 新增規則 `{county, threshold}` / Add rule |
| POST | `/api/subscriptions/delete` | 刪除規則 `{id}` / Delete rule |
| GET | `/api/export.csv` | 測站 CSV / Stations CSV |
| GET | `/api/export.csv?type=history` | 歷史 CSV / History CSV |

Grades: `good|moderate|usg|unhealthy|very_unhealthy|hazardous|unknown`.
Status: `ok|no_key|upstream_error`. Unknown never means good/safe.
Keys (`MOENV_API_KEY`, `CWA_API_KEY`) are env-only and never returned.
