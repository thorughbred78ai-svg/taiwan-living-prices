---
name: taiwan-living-prices
description: Check Taiwan living prices from keyless official open data - CPC fuel list prices, MOA wholesale produce prices with weekly changes, DGBAS CPI, a living-basket demo estimate and price-rise alert demos. Use when asked whether fuel, vegetables, fruit or consumer prices in Taiwan went up.
---

# Taiwan Living Prices / 台灣民生物價平台

Creator: HHHuang. License: MIT. Unofficial tool.

## Start
```bash
cargo run --release  # http://127.0.0.1:8929, no API key needed
```

## API (see docs/API.md)
- `GET /api/overview` fuel + wholesale produce + CPI + alerts + sources
- `GET /api/fuel`, `GET /api/agri`, `GET /api/cpi`, `GET /api/sources`
- `GET /api/basket?qty_cabbage=2` basket demo estimate
- `GET/POST /api/alerts`, `POST /api/alerts/delete`, `GET /api/export.csv`

```bash
curl -s http://127.0.0.1:8929/api/overview
```

## Limits / 安全
- Wholesale prices are not retail prices; basket and alerts are demos.
- Unknown never means prices are unchanged; stale caches are labelled.
- Egg/livestock retail prices and electricity/water tariffs are not
  connected (no stable keyless source); do not invent values for them.
- Binds 127.0.0.1, no login; creating/deleting alerts needs user confirmation.
