# Dependency audit / 相依套件稽核

Date: 2026-12-26. Direct dependencies: axum 0.8, tokio 1, serde 1,
serde_json 1, mimalloc 3 (optional, default). Full inventory: `docs/SBOM.md`.

- `cargo audit` was not installed on the build host, so no local RustSec
  scan result is claimed here. GitHub Dependabot alerts are enabled on the
  repository and are the ongoing check; review them before each release.
- 本機未安裝 cargo audit，故不宣稱 RustSec 掃描結果；repo 已啟用
  Dependabot alerts 作為持續檢查，發布前應檢視。
- Versions are pinned in `Cargo.lock`; build with `--locked`.
- Upstream data endpoints are fixed in code (CPC/MOA/DGBAS); no user input
  is used to construct upstream URLs except fixed date windows and the
  validated basket/alert parameters.
- 上游端點寫死於程式（中油/農業部/主計總處）；使用者輸入不參與上游 URL 組裝。
- After publication on 2026-12-26: GitHub Dependabot alerts = 0,
  secret-scanning alerts = 0; secret scanning and push protection enabled.
  Non-provider patterns / validity checks could not be enabled via API on
  this account (remained disabled).
- 發布後（2026-12-26）：Dependabot alerts 0、secret-scanning alerts 0；
  secret scanning 與 push protection 已啟用；non-provider patterns 與
  validity checks 以 API 啟用未成功（維持 disabled）。
