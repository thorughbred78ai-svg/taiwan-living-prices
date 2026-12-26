# Privacy / 隱私說明

- No accounts, no tracking, no analytics, no cookies.
  無帳號、無追蹤、無分析、無 cookie。
- The service binds 127.0.0.1 and stores only local operational state under
  `data/` (parsed upstream caches, CPC price snapshots, demo alert
  subscriptions). Nothing is uploaded anywhere.
  服務綁定 127.0.0.1，僅在本機 `data/` 存快取、油價快照與 demo 警示訂閱，
  不上傳任何資料。
- Outbound requests go only to the CPC, MOA and DGBAS open-data endpoints
  listed in README/`/api/sources`, with a descriptive User-Agent.
  對外請求僅至 README 列明的中油、農業部、主計總處開放資料端點。
- The Telegram example sends messages only to whitelisted chat IDs using a
  token supplied via environment variable by the operator.
  Telegram 範例僅以操作者自備 token 傳訊給白名單 chat。
