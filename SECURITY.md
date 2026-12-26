# Security Policy / 資安政策

Creator: HHHuang. License: MIT.

## Reporting / 通報
Please report vulnerabilities via GitHub Issues or Discussions on this
repository. Do not include API keys, tokens, or personal data in reports.
請透過本 repo 的 GitHub Issues 或 Discussions 通報，勿附上金鑰或個人資料。

## Design / 設計原則
- Binds `127.0.0.1` only, no login: do not expose directly to the internet.
  僅綁定 127.0.0.1、無登入，勿直接公開至網際網路。
- API keys (`MOENV_API_KEY`, `CWA_API_KEY`) are read from environment
  variables only, never stored in the repo, never logged, never returned to
  the frontend, and sent only to the official MOENV / CWA endpoints. Upstream
  requests run through `curl` with the URL passed via stdin config, so keys
  never appear in process arguments.
  金鑰僅由環境變數讀取，不入 repo、不記錄、不回傳前端，只送官方端點；
  curl 設定經 stdin 傳遞，金鑰不進 argv。
- No telemetry, no analytics, no third-party calls besides MOENV, CWA
  (optional), and map tiles (OpenStreetMap / NLSC) loaded by the browser.
- Local data (`data/history.json`, `data/subscriptions.json`) stays on the
  user's machine and is git-ignored.
- Dependencies are minimal (axum, tokio, serde, mimalloc) and monitored by
  Dependabot; secret scanning and push protection are enabled on GitHub.
- Release binaries ship with SHA256 checksums and a cosign signature bundle;
  see `docs/SIGNING.md` and `cosign.pub`.

## Supported versions / 支援版本
Only the latest release receives security fixes. 僅最新版本提供資安修正。
