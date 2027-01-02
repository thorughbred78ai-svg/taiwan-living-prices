# Taiwan Living Prices — Fuel, food and CPI at a glance

> **Pain point:** Household costs hide in separate agency releases. This tracks CPC fuel, wholesale produce prices and DGBAS CPI in one bilingual dashboard.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-living-prices && cd taiwan-living-prices && cargo run --release → http://127.0.0.1:8929`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣民生物價平台 / Taiwan Living Prices

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![Creator](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

[繁體中文](#繁體中文) | [English](#english)

![screenshot](docs/screenshot.png)

## 繁體中文

東西變貴了嗎？本平台把中油牌價、農產品批發價、CPI 物價指數三個官方開放
資料（全部免金鑰）放在同一頁：目前價格、趨勢圖、本週漲跌、民生籃子估算
（demo）、CSV 匯出、漲幅警示訂閱（demo）。抓不到就標「無法判讀」，不假造。

### 功能
- 中油牌價：98/95/92 無鉛、酒精汽油、超級柴油等目前牌價與生效日；中油僅
  公布目前牌價，趨勢靠本機快照累積（初期點數少屬正常）
- 農產品批發價（農業部）：甘藍、青蔥、番茄、洋蔥、馬鈴薯、胡蘿蔔、菠菜、
  小白菜、香蕉、金鑽鳳梨、番石榴、椪柑近 15 天批發平均價（交易量加權，
  元/公斤）與本週漲跌；休市日跳過
- CPI（主計總處）：總指數、食物、蔬菜、水果、蛋類、外食費、居住、房租、
  水電燃氣、電費、交通及通訊、油料費近 25 個月指數與年增率（基期 110年=100）
- 民生籃子估算 demo：自訂公斤數 × 批發價估算籃子成本與本週變化（非零售價）
- 漲幅警示 demo：本機訂閱門檻、本機判讀（已觸發／未觸發／無法判讀）
- CSV 匯出、雙語 UI、Telegram 推播範例（`telegram/`）、AI Agent SKILL/API/MCP 說明

### 資料來源（2026-12-26 實測免金鑰）
| 資料 | 來源 | 實測 |
|---|---|---|
| 中油牌價 | `vipmbr.cpc.com.tw/openData/MainProdListPrice`（data.gov.tw 6339） | 200，95無鉛 32.7 元/公升，生效 2026-12-21 |
| 農產品批發價 | `data.moa.gov.tw` FarmTransData | 200，單次上限約 9999 列，以 3 天一窗抓近 15 天 |
| CPI | `ws.dgbas.gov.tw` pr0101a1m.xml（data.gov.tw 6019） | 200，約 15.8MB，最新 2026-11，快取 12 小時 |
| 雞蛋/畜產零售價、電價/水價 | 未串接 | 未找到穩定免金鑰來源，僅官方連結，不假造 |

### 快速開始
```bash
cargo run --release        # http://127.0.0.1:8929（免金鑰）
```
或下載 Release binary 直接執行。systemd socket activation 範例見 `systemd/`
（閒置 600 秒自動退出，`IDLE_TIMEOUT_SECS=0` 可停用）。

### 誠實邊界
- 非官方工具，正式數值以中油、農業部、主計總處公布為準
- 批發價不是零售價；籃子與警示皆為 demo，不是超市總價或官方通知
- 抓取失敗/資料不足一律「無法判讀」；快取會標示狀態與抓取時間，不冒充即時
- 本機 127.0.0.1 無登入，勿直接公開至網際網路

Creator: HHHuang。相關專案見 [台灣水資源開放系列](https://github.com/thorughbred78ai-svg/taiwan-water-open-series)。

## English

Are things getting more expensive? This platform puts three keyless official
open datasets on one page: CPC fuel list prices, MOA wholesale produce prices
and DGBAS CPI — current prices, trend charts, weekly changes, a living-basket
estimate (demo), CSV export and price-rise alert subscriptions (demo).
Anything that cannot be fetched is shown as "unknown", never fabricated.

### Features
- CPC list prices: 98/95/92 unleaded, ethanol gasoline, premium diesel and
  more, with effective dates; CPC publishes current prices only, so the trend
  is accumulated local snapshots
- MOA wholesale produce: cabbage, scallions, tomato, onion, potato, carrot,
  spinach, bok choy, banana, golden pineapple, guava and ponkan over the last
  15 days (volume-weighted NT$/kg) with weekly changes; closed-market days skipped
- DGBAS CPI: all items, food, vegetables, fruit, eggs, dining out, housing,
  rent, utilities, electricity, transport/communication and motor fuel over
  25 months with YoY rates (base 2021=100)
- Living basket demo: your kilograms times wholesale prices (not retail)
- Price-rise alert demo: local subscriptions evaluated locally
  (triggered / not triggered / unknown)
- CSV export, bilingual UI, Telegram example (`telegram/`), SKILL/API/MCP docs

### Data sources (probed keyless, 2026-12-26)
| Data | Source | Probe |
|---|---|---|
| CPC fuel | `vipmbr.cpc.com.tw/openData/MainProdListPrice` (data.gov.tw 6339) | 200; 95 unleaded NT$32.7/litre, effective 2026-12-21 |
| Wholesale produce | `data.moa.gov.tw` FarmTransData | 200; ~9999-row cap, fetched in 3-day windows over 15 days |
| CPI | `ws.dgbas.gov.tw` pr0101a1m.xml (data.gov.tw 6019) | 200; ~15.8MB, latest 2026-11, cached 12h |
| Egg/livestock retail, electricity/water tariffs | Not connected | No stable keyless source found; official links only |

### Quick start
```bash
cargo run --release        # http://127.0.0.1:8929 (no key needed)
```
Or run the Release binary. See `systemd/` for socket activation
(idle-exit after 600s; `IDLE_TIMEOUT_SECS=0` disables).

### Honest limits
- Unofficial tool; official CPC, MOA and DGBAS publications prevail
- Wholesale is not retail; basket and alerts are demos, not a supermarket
  total or an official notification service
- Fetch failures or insufficient data are always "unknown"; caches are
  labelled with status and fetch time, never passed off as live
- Binds 127.0.0.1 with no login; do not expose directly to the internet

Creator: HHHuang. See also the [Taiwan Water Open Series](https://github.com/thorughbred78ai-svg/taiwan-water-open-series).

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務與內嵌 UI 可離線開啟，但上游資料查詢需連線至官方來源（部分來源另需 API 金鑰）；斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service and embedded UI open offline, but upstream data queries require reaching the official sources (some also need an API key); when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
