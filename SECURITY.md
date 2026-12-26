# Security Policy / 資安政策

## Reporting / 通報
Please report vulnerabilities via GitHub Security Advisories (private
vulnerability reporting) or Issues if no sensitive detail is involved.
請透過 GitHub Security Advisories 私下通報漏洞；不含敏感細節者可用 Issues。

## Scope / 範圍
- This service binds `127.0.0.1:8929` with no login by design. Do not expose
  it directly to the internet; put it behind your own authenticated reverse
  proxy if remote access is needed.
  本服務設計上綁定 `127.0.0.1:8929` 且無登入，勿直接公開至網際網路。
- No API keys are required or stored. Upstream fetches go only to CPC, MOA
  and DGBAS open-data endpoints listed in README. The Telegram example reads
  its token from environment variables only.
  本專案不需也不儲存任何金鑰；上游僅連中油、農業部、主計總處開放資料端點。
  Telegram 範例的 token 只讀環境變數。
- Local state (`data/`: caches, fuel snapshots, demo alerts) is gitignored
  and never uploaded.
  本機狀態（`data/`）已列入 .gitignore，不會上傳。

## Release integrity / 發布完整性
Release binaries ship with `SHA256SUMS` and a cosign signature bundle.
Verify with the public key in `cosign.pub`; see `docs/SIGNING.md`.
Release binary 附 SHA256SUMS 與 cosign 簽章 bundle，公鑰見 `cosign.pub`。
