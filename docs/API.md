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
| GET | `/api/timeseries` | 歷線目錄（全國/縣市平均與最高 AQI、測站數）/ Time-series catalog |
| GET | `/api/timeseries?series=<id>&limit=<n>` | 單一歷線查詢（未知 id 回 404）/ Single series query (404 on unknown id) |
| GET | `/api/timeseries.csv?series=<id>` | 歷線 CSV（省略 series 為全部長格式）/ Series CSV (omit series for all, long format) |
| GET | `/api/indicators` | 指標儀表板（分級分布/完整度/PM 彙總/新鮮度/快照）/ Indicator dashboard |
| GET | `/api/uv` | CWA 紫外線（需 `CWA_API_KEY`）/ CWA UV index |
| GET | `/api/subscriptions` | 訂閱規則 demo 與目前狀態 / Demo rules + state |
| POST | `/api/subscriptions` | 新增規則 `{county, threshold}` / Add rule |
| POST | `/api/subscriptions/delete` | 刪除規則 `{id}` / Delete rule |
| GET | `/api/export.csv` | 測站 CSV / Stations CSV |
| GET | `/api/export.csv?type=history` | 歷史 CSV / History CSV |

Series ids: `national_avg_aqi`, `national_max_aqi`, `stations_with_aqi`,
`station_count`, `county_avg_aqi:<county>`, `county_max_aqi:<county>`
(county series appear once snapshots exist). Series derive only from local
snapshots accumulated after successful MOENV fetches; no key/no snapshots
=> `judgement: "cannot_judge"` with empty points, never good/safe.
Indicators are local aggregates, not official alerts; missing data is
`cannot_judge` with `value: null`.
Grades: `good|moderate|usg|unhealthy|very_unhealthy|hazardous|unknown`.
Status: `ok|no_key|upstream_error`. Unknown never means good/safe.
Keys (`MOENV_API_KEY`, `CWA_API_KEY`) are env-only and never returned.
