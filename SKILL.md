---
name: taiwan-air-quality
description: Check Taiwan MOENV air quality (AQI) by station and county, with official health guidance, local history snapshots, time-series catalog, indicator dashboard and CSV export. Use when asked about Taiwan air quality, AQI, PM2.5 or UV index.
---

# Taiwan Air Quality (AQI) / 台灣空氣品質

Creator: HHHuang. License: MIT. Unofficial tool.

## Start
```bash
export MOENV_API_KEY=...   # user-supplied, never commit; apply at data.moenv.gov.tw
export CWA_API_KEY=...     # optional, UV index
cargo run --release        # http://127.0.0.1:8928
```

## API (see docs/API.md)
- `GET /api/aqi` cached (10 min) stations + county summary + worst station
- `POST /api/refresh` force a fresh MOENV fetch
- `GET /api/counties`, `GET /api/grades`, `GET /api/history`, `GET /api/uv`
- `GET /api/timeseries` catalog, `?series=<id>&limit=<n>` query, `/api/timeseries.csv`
- `GET /api/indicators` dashboard (band distribution, completeness, PM aggregates, freshness)
- `GET /api/subscriptions`, `POST /api/subscriptions` (demo rules)
- `GET /api/export.csv`, `GET /api/export.csv?type=history`

```bash
curl -s http://127.0.0.1:8928/api/aqi
```

## Limits / 安全
- Unknown is never good/safe; no key means cannot judge. There is no keyless
  live AQI source (probed 2026-12-26); do not scrape or fabricate data.
- History/time series are accumulated local snapshots, not an official archive;
  no key/no snapshots => `cannot_judge`, never good/safe. Indicators are local
  aggregates, not official alerts.
- Keys come from env vars only; never paste keys into chat or repos.
- Binds 127.0.0.1, no login; write actions need user confirmation.
