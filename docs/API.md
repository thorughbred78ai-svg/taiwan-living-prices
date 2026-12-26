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
