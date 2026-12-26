#!/bin/sh
# taiwan-living-prices examples (localhost)
curl -s http://127.0.0.1:8929/healthz
curl -s http://127.0.0.1:8929/api/overview
curl -s http://127.0.0.1:8929/api/fuel
curl -s http://127.0.0.1:8929/api/agri
curl -s http://127.0.0.1:8929/api/cpi
curl -s "http://127.0.0.1:8929/api/basket?qty_cabbage=2&qty_banana=1"
curl -s http://127.0.0.1:8929/api/export.csv
# curl -s -X POST http://127.0.0.1:8929/api/alerts -H 'Content-Type: application/json' -d '{"item_id":"cabbage","threshold_pct":10}'
