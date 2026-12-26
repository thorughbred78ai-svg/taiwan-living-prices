# Release signing / 發布簽章

Release artifacts are signed with cosign (key pair held offline by the
maintainer; the private key is never in this repo). The public key is
`cosign.pub` in the repo root.

Verify a downloaded release:

```bash
sha256sum -c SHA256SUMS
cosign verify-blob --key cosign.pub \
  --bundle taiwan-living-prices-x86_64-unknown-linux-gnu.tar.gz.cosign.bundle \
  taiwan-living-prices-x86_64-unknown-linux-gnu.tar.gz
```

Release 附 SHA256SUMS 與 cosign bundle；私鑰由維護者離線保管、不入 repo，
公鑰為 repo 根目錄 `cosign.pub`，驗證指令如上。
