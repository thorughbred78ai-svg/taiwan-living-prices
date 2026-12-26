# Reproducible build / 可重現建置

Requirements: Rust stable (edition 2021), system `curl` at runtime.

```bash
cargo build --release --locked
./target/release/taiwan-living-prices   # http://127.0.0.1:8929
cargo test
```

- Dependencies are pinned in `Cargo.lock`; build with `--locked`.
- mimalloc is the default allocator feature; `--no-default-features` reverts
  to the system allocator. On memory-constrained hosts set
  `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` (see `systemd/`).
- Release profile: opt-level 3, fat LTO, codegen-units 1, panic=abort, strip.
- No API keys or network access are needed to build; network is used only at
  runtime to fetch CPC/MOA/DGBAS open data.
- 需求：Rust stable 與執行期系統 curl；相依版本鎖定於 Cargo.lock，請以
  `--locked` 建置；建置不需金鑰，網路僅於執行期抓取開放資料。
