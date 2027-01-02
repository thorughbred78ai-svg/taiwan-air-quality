# Taiwan Air Quality — Is the air safe to breathe today?

> **Pain point:** AQI numbers without health context do not help decisions. This maps MOENV stations with county summaries and plain-language health guidance.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-air-quality && cd taiwan-air-quality && cargo run --release → http://127.0.0.1:8928`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣空氣品質 AQI 平台 / Taiwan Air Quality (AQI) Platform

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![Creator](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

[繁體中文](#繁體中文) | [English](#english)

![screenshot](docs/screenshot.png)

## 繁體中文

今天空氣好嗎？本平台彙整環境部 MOENV 全台 AQI 測站：GIS 地圖、縣市彙總、
官方分級健康建議、本機歷史快照趨勢與 CSV 匯出，讓你一眼看懂空氣品質。

### 功能
- 測站地圖（MapLibre GL JS，OpenStreetMap／國土測繪中心 NLSC 底圖切換），依 AQI 分級著色
- AQI 官方六級分級（良好／普通／對敏感族群不健康／對所有族群不健康／非常不健康／危害）與健康建議
- 縣市彙總（平均／最高 AQI、最差測站）、測站明細篩選搜尋（PM2.5、PM10、O3 等）
- 歷史趨勢：本機快照累積（服務運行且抓取成功時記錄，未運行期間無資料，明確標示）
- 時間序列歷線：`/api/timeseries` 目錄＋查詢（全國/縣市平均與最高 AQI、測站數；`.csv` 匯出）、圖表 UI；無金鑰/無快照一律 `cannot_judge`，不假造、不標良好
- 指標儀表板：`/api/indicators`＋UI 面板（AQI 分級分布、測站/縣市完整度、PM2.5/PM10/O3 彙總、資料新鮮度、快照數）；本機彙總非官方警戒，無資料明示無法判讀
- CSV 匯出（測站明細／歷史快照）、訂閱規則 demo（本機門檻比對）
- 氣象署 CWA 紫外線指數（選配 `CWA_API_KEY`）、Telegram 推播範例（`telegram/`）、AI Agent SKILL/API/MCP 說明

### 資料來源（2026-12-26 實測）
- 環境部 MOENV `AQX_P_432`（空氣品質指標 AQI，每小時）：**需使用者自備
  `api_key`**（至 [環境資料開放平臺](https://data.moenv.gov.tw) 註冊申請）。
  無金鑰實測回「api_key 不存在。」；政府資料開放平臺 dataset 40448 亦指向同一
  API，**無免金鑰即時 AQI 來源**，本專案不爬取、不假造、不內建任何金鑰。
- 氣象署 CWA `O-A0005-001` 紫外線：需自備 `CWA_API_KEY`（無金鑰實測 401）。

### 快速開始
```bash
# 金鑰只放本機環境變數，勿入 repo、勿經聊天
export MOENV_API_KEY=你的api_key
export CWA_API_KEY=你的CWA金鑰   # 選配，紫外線
cargo run --release              # http://127.0.0.1:8928
```
或下載 Release binary 後以相同環境變數執行。systemd socket activation 範例見 `systemd/`。

### 誠實邊界
- 非官方工具，正式資訊以[環境部空氣品質監測網](https://airtw.moenv.gov.tw)為準
- 無金鑰／抓取失敗／測站無值一律「無法判讀」，**不標示良好或安全**
- 歷史趨勢/歷線為本機快照累積，非官方歷史資料庫；服務未運行期間無資料
- 指標為本機彙總，非官方警戒或官方全國指標
- 金鑰不儲存、不記錄、不回傳前端，只送往 MOENV／CWA 官方端點
- 本機 127.0.0.1 無登入，勿直接公開至網際網路

Creator: HHHuang。相關專案見 [台灣水資源開放系列](https://github.com/thorughbred78ai-svg/taiwan-water-open-series)。

## English

How is the air today? This platform aggregates MOENV AQI stations across
Taiwan: GIS map, county summary, official health guidance, local history
snapshots and CSV export.

### Features
- Station map (MapLibre GL JS, OpenStreetMap / NLSC basemap toggle), colored by AQI band
- Official six AQI bands (Good / Moderate / USG / Unhealthy / Very unhealthy /
  Hazardous) with health guidance for the general public and sensitive groups
- County summary (average / max AQI, worst station), station filtering and
  search (PM2.5, PM10, O3, ...)
- History trend from accumulated local snapshots (recorded only while the
  service runs and fetches succeed; gaps are labelled, never backfilled)
- Time series: `/api/timeseries` catalog + query (national/county average and
  max AQI, station counts; `.csv` export) with a chart UI; no key or no
  snapshots is always `cannot_judge`, never fabricated or shown as good
- Indicator dashboard: `/api/indicators` + UI panel (AQI band distribution,
  station/county completeness, PM2.5/PM10/O3 aggregates, data freshness,
  snapshot count); local aggregates, not official alerts, missing data is
  explicitly cannot-judge
- CSV export (stations / history), subscription-rule demo (local threshold check)
- CWA UV index (optional `CWA_API_KEY`), Telegram push example (`telegram/`),
  AI Agent SKILL/API/MCP docs

### Data sources (probed 2026-12-26)
- MOENV `AQX_P_432` (hourly AQI): **user-supplied `api_key` required**
  (register at the [MOENV open data platform](https://data.moenv.gov.tw)).
  Without a key the API replies "api_key 不存在。"; data.gov.tw dataset 40448
  points to the same API. **There is no keyless live AQI source**; this
  project does not scrape, fabricate, or bundle any key.
- CWA `O-A0005-001` UV index: user-supplied `CWA_API_KEY` (401 without one).

### Quick start
```bash
export MOENV_API_KEY=your-api-key
export CWA_API_KEY=your-cwa-key   # optional, UV index
cargo run --release               # http://127.0.0.1:8928
```

### Honest limits
- Unofficial tool; the [official MOENV air quality site](https://airtw.moenv.gov.tw) prevails
- No key, a failed fetch, or a station without a value is always "unknown",
  **never good or safe**
- History/time series are accumulated local snapshots, not an official archive
- Indicators are local aggregates, not official alerts or a national index
- Keys are never stored, logged, or returned to the frontend; they are sent
  only to the official MOENV / CWA endpoints
- Binds 127.0.0.1 with no login; do not expose directly to the internet
- Station names are upstream proper nouns and stay in Chinese in English mode;
  county names are mapped to English

Creator: HHHuang. See also the [Taiwan Water Open Series](https://github.com/thorughbred78ai-svg/taiwan-water-open-series).

## 地圖引擎 / Map engine

- 繁體中文：互動地圖使用 MapLibre GL JS 4.7.1 與 OpenFreeMap 向量圖磚（OpenStreetMap 資料）；NLSC 臺灣通用電子地圖與 WMS 疊圖仍可切換。縮放、拖曳、popup 與搜尋行為維持不變；無資料或無法判讀時不標示安全。
- English: Interactive maps use MapLibre GL JS 4.7.1 with OpenFreeMap vector tiles (OpenStreetMap data); NLSC e-Map raster and WMS overlays remain switchable. Zoom, pan, popups and search are preserved; missing or cannot-judge data is never shown as safe.

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
