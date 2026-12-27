# MCP — taiwan-air-quality

本專案**未內建 MCP Server**；AI Agent 請用 `SKILL.md` + REST API（見 `docs/API.md`），
或以通用 HTTP-to-MCP wrapper 對應下列工具（範例未隨專案出貨測試）：

| Suggested tool | HTTP |
|---|---|
| `aqi_now` | `GET /api/aqi` |
| `aqi_counties` | `GET /api/counties` |
| `aqi_grades` | `GET /api/grades` |
| `aqi_history` | `GET /api/history` |
| `aqi_timeseries` | `GET /api/timeseries`（`?series=<id>` 查詢） |
| `aqi_indicators` | `GET /api/indicators` |
| `uv_now` | `GET /api/uv` |
| `aqi_refresh` | `POST /api/refresh`（需使用者確認） |

This project has **no built-in MCP server**; use SKILL.md + REST, or wrap the
endpoints above with a generic HTTP-to-MCP wrapper (example not shipped/tested).
