# Changelog

## v1.2.0 — 2026-12-27

- 時間序列歷線：`/api/timeseries` 目錄＋查詢（全國/縣市平均與最高 AQI、
  測站數）、`/api/timeseries.csv` 匯出、圖表 UI。歷線源自本機快照累積；
  無 MOENV 金鑰/無快照一律 `cannot_judge`，不假造、不標良好或安全。
- 指標儀表板：`/api/indicators`＋UI 面板（AQI 分級分布、測站/縣市完整度、
  PM2.5/PM10/O3 本機彙總、資料新鮮度、歷史快照數）；非官方警戒，
  無資料明示無法判讀。
- Time series: `/api/timeseries` catalog + query (national/county average and
  max AQI, station counts), `/api/timeseries.csv` export, chart UI. Series
  come from accumulated local snapshots; no MOENV key / no snapshots is
  always `cannot_judge`, never fabricated or shown as good/safe.
- Indicator dashboard: `/api/indicators` + UI panel (AQI band distribution,
  station/county completeness, PM2.5/PM10/O3 local aggregates, data
  freshness, snapshot count); not official alerts, missing data is
  explicitly cannot-judge.
- 雙語 UI/README/SKILL/API/MCP/Telegram 文件同步。Bilingual docs synced.

## v1.1.1 — 2026-12-27

- Graceful bind-failure exit; `PORT`/`BIND_ADDR` override.

## v1.1.0 — 2026-12-27

- MapLibre GL JS vector-tile map replaces Leaflet.

## v1.0.0 — 2026-12-26

- Initial release: MOENV AQI station map, county summary, health guidance,
  local history snapshots, CSV export (user-supplied key).

## Unreleased
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
