# MCP — taiwan-living-prices

本專案**未內建 MCP Server**；AI Agent 請用 `SKILL.md` + REST API（見
`docs/API.md`），或以通用 HTTP-to-MCP wrapper 對應下列工具（範例未隨專案
出貨測試）：

| Suggested tool | HTTP |
|---|---|
| `living_prices_overview` | `GET /api/overview` |
| `fuel_prices` | `GET /api/fuel` |
| `wholesale_produce` | `GET /api/agri` |
| `cpi` | `GET /api/cpi` |
| `basket_estimate` | `GET /api/basket?qty_cabbage=2` |
| `price_alerts` | `GET /api/alerts`（新增/刪除需使用者確認） |

This project has **no built-in MCP server**; use SKILL.md + REST, or wrap the
endpoints above with a generic HTTP-to-MCP wrapper (example not shipped/tested).
