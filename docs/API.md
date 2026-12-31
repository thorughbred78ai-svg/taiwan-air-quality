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

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
