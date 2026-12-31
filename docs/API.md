# API — taiwan-living-prices

Base: `http://127.0.0.1:8929` (no login, localhost only)

| Method | Path | 說明 / Description |
|---|---|---|
| GET | `/` | 雙語 UI / Bilingual UI |
| GET | `/healthz` | 健康檢查 / Health |
| GET | `/api/overview` | 油價＋批發價＋CPI＋警示＋來源彙總 / Combined overview |
| GET | `/api/fuel` | 中油目前牌價與本機快照歷史 / CPC list prices + local snapshots |
| GET | `/api/agri` | 12 項農產品近 15 天批發價、本週漲跌、籃子序列 / Wholesale prices, weekly change, basket series |
| GET | `/api/cpi` | CPI 12 分類近 25 個月指數與年增率 / CPI indices and YoY |
| GET | `/api/sources` | 資料來源與串接狀態（含未串接）/ Sources incl. not-connected |
| GET | `/api/basket?qty_cabbage=2&qty_banana=1` | 籃子 demo 估算（自訂公斤數）/ Basket demo estimate |
| GET | `/api/alerts` | 警示 demo 清單與判讀 / Alert demo list and evaluation |
| POST | `/api/alerts` | 新增警示 `{"item_id":"cabbage","threshold_pct":10,"direction":"rise"}` |
| POST | `/api/alerts/delete` | 刪除警示 `{"id":123}` |
| GET | `/api/export.csv` | 油價/批發價/CPI CSV 匯出 / CSV export |

Status values: `ok | partial | stale_cache | unknown`. Unknown never means
prices are unchanged. Alert status: `triggered | not_triggered | unknown`;
insufficient data is `unknown`, never `not_triggered`.
狀態：`ok | partial | stale_cache | unknown`；無法判讀不代表價格未變。
警示狀態資料不足時為 `unknown`，不顯示未觸發。

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
