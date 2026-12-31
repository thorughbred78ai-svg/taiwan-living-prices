// 台灣民生物價平台 / Taiwan Living Prices
// Creator: HHHuang. License: MIT.
//
// 目的：把民眾最常問的「東西變貴了嗎」拆成可查證的官方開放資料：
//       中油牌價、農產品批發價（農業部）、消費者物價指數 CPI（主計總處），
//       附價格趨勢、本週漲跌、民生籃子估算（demo）、CSV 匯出與漲幅警示（demo）。
//
// 資料來源（2026-12-26 實測，全部免金鑰）：
//   1. 中油主產品牌價 JSON（政府資料開放平臺 dataset 6339 資源連結）
//      https://vipmbr.cpc.com.tw/openData/MainProdListPrice
//      實測 200：98無鉛 34.7、95無鉛 32.7、92無鉛 31.2、超級柴油 29.9 元/公升，
//      牌價生效日期 1151221。僅「目前牌價」，無歷史序列；趨勢靠本機快照累積。
//      中油舊端點 GetOilPriceJson.aspx / historyprice.aspx 實測 404，不使用。
//   2. 農業部農產品交易行情 FarmTransData
//      https://data.moa.gov.tw/Service/OpenData/FromM/FarmTransData.aspx
//      ?StartDate=115.12.24&EndDate=115.12.26（民國年.月.日）實測 200 JSON。
//      注意：單次回傳上限約 9999 列（約 4 天全市場），故以 3 天一窗、共 5 窗
//      抓近 15 天；休市列（作物名稱=休市、平均價=0）與 null 名稱一律排除。
//      價格為批發市場平均價（元/公斤），交易量加權；非零售價。
//   3. 主計總處消費者物價基本分類指數（政府資料開放平臺 dataset 6019）
//      https://ws.dgbas.gov.tw/001/Upload/461/relfile/11525/230555/pr0101a1m.xml
//      實測 200，約 15.8MB XML，1981M01 起、最新 2026M11，基期民國110年=100。
//      每項含 TYPE=原始值 與 年增率(%) 兩種，必須分開取（混取會取到年增率小數）。
//      解析後快取 12 小時（data/cpi_cache.json），避免 socket 重啟重抓 15MB。
// 未串接（誠實標示，不假造）：雞蛋/畜產零售價、台電電價、自來水水價等
//   探測時未找到穩定免金鑰機器可讀來源，UI 僅給官方連結並標示未串接。
// 誠實邊界：非官方工具；抓取失敗/無資料一律「無法判讀」，不以舊值或推估冒充
//   即時值（快取會標示抓取時間）；籃子估算為批發價 demo，非超市零售總價；
//   警示為本機 demo 訂閱，非官方通知服務。
// 上游抓取以系統 curl 子程序進行（與同系列專案一致）。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::{Query, State},
    http::header,
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod ai_feature;
mod ai_status;
const INDEX: &str = include_str!("index.html");
const APP_UA: &str = "taiwan-living-prices/1.0 (open source; contact via GitHub)";
const CPC_URL: &str = "https://vipmbr.cpc.com.tw/openData/MainProdListPrice";
const MOA_URL: &str = "https://data.moa.gov.tw/Service/OpenData/FromM/FarmTransData.aspx";
const CPI_URL: &str =
    "https://ws.dgbas.gov.tw/001/Upload/461/relfile/11525/230555/pr0101a1m.xml";
const FUEL_TTL: i64 = 3600;
const AGRI_TTL: i64 = 6 * 3600;
const CPI_TTL: i64 = 12 * 3600;

// (id, name_zh, name_en, MOA 作物名稱 prefix, default basket kg)
const BASKET: &[(&str, &str, &str, &str, f64)] = &[
    ("cabbage", "甘藍（高麗菜）", "Cabbage", "甘藍-", 2.0),
    ("scallion", "青蔥", "Scallions", "青蔥-", 0.5),
    ("tomato", "番茄", "Tomato", "番茄-", 1.0),
    ("onion", "洋蔥", "Onion", "洋蔥-", 1.0),
    ("potato", "馬鈴薯", "Potato", "馬鈴薯-", 1.0),
    ("carrot", "胡蘿蔔", "Carrot", "胡蘿蔔-", 0.5),
    ("spinach", "菠菜", "Spinach", "菠菜-", 0.5),
    ("bokchoy", "小白菜", "Bok choy", "小白菜-", 1.0),
    ("banana", "香蕉", "Banana", "香蕉", 1.0),
    ("pineapple", "金鑽鳳梨", "Golden pineapple", "鳳梨-金鑽", 1.0),
    ("guava", "番石榴（芭樂）", "Guava", "番石榴-", 1.0),
    ("ponkan", "椪柑", "Ponkan", "椪柑", 1.0),
];

// (id, name_zh, name_en, DGBAS Item prefix before "(指數基期")
const CPI_ITEMS: &[(&str, &str, &str, &str)] = &[
    ("total", "總指數", "All items", "總指數"),
    ("food", "食物類", "Food", "一.食物類"),
    ("vegetables", "蔬菜", "Vegetables", "7.蔬菜"),
    ("fruit", "水果", "Fruit", "9.水果"),
    ("eggs", "蛋類", "Eggs", "4.蛋類"),
    ("dining_out", "外食費", "Meals away from home", "17.外食費"),
    ("housing", "居住類", "Housing", "三.居住類"),
    ("rent", "房租", "Rent", "1.房租"),
    ("utilities", "水電燃氣", "Water, electricity and gas", "5.水電燃氣"),
    ("electricity", "電費", "Electricity", "(3)電費"),
    ("transport_comm", "交通及通訊類", "Transportation and communication", "四.交通及通訊類"),
    ("fuel_cpi", "油料費", "Motor fuel", "2.油料費"),
];

fn fuel_name_en(zh: &str) -> &'static str {
    match zh {
        "98無鉛汽油" => "98 unleaded gasoline",
        "95無鉛汽油" => "95 unleaded gasoline",
        "92無鉛汽油" => "92 unleaded gasoline",
        "酒精汽油" => "Ethanol gasoline",
        "95E3酒精汽油" => "95 E3 ethanol gasoline",
        "超級柴油" => "Premium diesel",
        "海運輕柴油" => "Marine light diesel",
        "海運重柴油" => "Marine heavy diesel",
        "特種低硫燃料油" => "Special low-sulfur fuel oil",
        "低硫燃料油(S:0.5%)" => "Low-sulfur fuel oil (S:0.5%)",
        "發電用低硫燃料油(S:0.5%)" => "Low-sulfur fuel oil for power generation",
        "低硫高流動點燃料油(S:0.5%)" => "Low-sulfur high-pour-point fuel oil",
        "輕裂燃料油" => "Light cracked fuel oil",
        "低硫燃料油(0.3%)" => "Low-sulfur fuel oil (0.3%)",
        _ => "CPC product",
    }
}

fn now_epoch() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// days since Unix epoch -> (y,m,d) civil (Howard Hinnant algorithm)
fn civil_from_days(z0: i64) -> (i64, u32, u32) {
    tw_data_utils::civil_from_days(z0)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    tw_data_utils::days_from_civil(y, m, d)
}

/// Taipei (UTC+8) date `offset_days` from today: (iso "2026-12-26", roc "115.12.26")
fn taipei_date(offset_days: i64) -> (String, String) {
    let days = (now_epoch() + 8 * 3600).div_euclid(86400) + offset_days;
    let (y, m, d) = civil_from_days(days);
    (format!("{y:04}-{m:02}-{d:02}"), format!("{}.{m:02}.{d:02}", y - 1911))
}

/// "115.12.26" (ROC) -> "2026-12-26"; None if unparsable
fn roc_to_iso(s: &str) -> Option<String> {
    let p: Vec<i64> = s.trim().split('.').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 || p[0] < 1 || !(1..=12).contains(&p[1]) || !(1..=31).contains(&p[2]) {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02}", p[0] + 1911, p[1], p[2]))
}

/// "1151221" (ROC compact) -> "2026-12-21"
fn roc_compact_to_iso(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() != 7 || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let y: i64 = s[0..3].parse().ok()?;
    let m: i64 = s[3..5].parse().ok()?;
    let d: i64 = s[5..7].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(format!("{:04}-{m:02}-{d:02}", y + 1911))
}

fn pct_change(new: f64, old: f64) -> Option<f64> {
    if old <= 0.0 || !new.is_finite() || !old.is_finite() {
        None
    } else {
        Some((new - old) / old * 100.0)
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn csv_escape(s: &str) -> String {
    tw_data_utils::csv_escape(s)
}

fn data_dir() -> std::path::PathBuf {
    std::env::var("LIVING_PRICES_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("data"))
}

fn load_json_file(name: &str) -> Option<Value> {
    std::fs::read_to_string(data_dir().join(name))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn save_json_file(name: &str, v: &Value) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(s) = serde_json::to_string(v) {
        let tmp = dir.join(format!("{name}.tmp"));
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, dir.join(name));
        }
    }
}

fn curl_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Fetch via curl subprocess; config on stdin so nothing sensitive hits argv.
async fn curl_fetch(url: &str, timeout_secs: u64) -> Result<(u16, Vec<u8>), String> {
    let mut cfg = String::new();
    cfg.push_str("silent\nshow-error\ncompressed\nlocation\n"); // CPC endpoint 301-redirects to lowercase path (probed 2026-12-26)
    cfg.push_str(&format!("max-time = {timeout_secs}\n"));
    cfg.push_str(&format!("user-agent = \"{}\"\n", curl_escape(APP_UA)));
    cfg.push_str("write-out = \"\\n%{http_code}\"\n");
    cfg.push_str(&format!("url = \"{}\"\n", curl_escape(url)));
    let mut child = tokio::process::Command::new("curl")
        .args(["-K", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    use tokio::io::AsyncWriteExt;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(cfg.as_bytes()).await;
    }
    let out = child.wait_with_output().await.map_err(|e| format!("curl wait failed: {e}"))?;
    // body may be large (CPI XML ~16MB); split trailing "\nNNN" status marker
    let stdout = out.stdout;
    let (body, code) = match stdout.iter().rposition(|b| *b == b'\n') {
        Some(i) => {
            let code = String::from_utf8_lossy(&stdout[i + 1..]).trim().parse::<u16>().unwrap_or(0);
            (stdout[..i].to_vec(), code)
        }
        None => (stdout, 0),
    };
    if code == 0 {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "upstream empty response".into() } else { err.chars().take(200).collect() });
    }
    Ok((code, body))
}

// ---------- CPC fuel ----------

fn parse_cpc(v: &Value) -> Vec<Value> {
    let mut items = Vec::new();
    if let Some(arr) = v.as_array() {
        for r in arr {
            let name_zh = r["產品名稱"].as_str().unwrap_or("").trim().to_string();
            let price = r["參考牌價_金額"].as_f64();
            if name_zh.is_empty() || price.is_none() {
                continue;
            }
            let unit_zh = r["計價單位"].as_str().unwrap_or("").trim().to_string();
            let unit_en = if unit_zh.contains("公升") {
                "NT$/litre"
            } else if unit_zh.contains("公秉") {
                "NT$/kilolitre"
            } else {
                "NT$"
            };
            let cat_zh = r["型別名稱"].as_str().unwrap_or("").trim().to_string();
            let cat_en = if cat_zh.contains("汽柴油") { "Gasoline/diesel retail" } else { "Other CPC products" };
            items.push(json!({
                "name_zh": name_zh,
                "name_en": fuel_name_en(&name_zh),
                "code": r["產品編號"].as_str().unwrap_or("").trim(),
                "price": price,
                "unit_zh": unit_zh,
                "unit_en": unit_en,
                "category_zh": cat_zh,
                "category_en": cat_en,
                "effective_date": r["牌價生效日期"].as_str().and_then(roc_compact_to_iso),
            }));
        }
    }
    items
}

async fn fetch_fuel(state: &Arc<AppState>) -> Value {
    let now = now_epoch();
    match curl_fetch(CPC_URL, 25).await {
        Ok((200, body)) => match serde_json::from_slice::<Value>(&body) {
            Ok(v) => {
                let items = parse_cpc(&v);
                if items.is_empty() {
                    return fuel_error("parse_empty");
                }
                // local snapshot history (CPC publishes current price only)
                let snap = json!({"fetched_at": now, "items": items.iter().map(|i| json!({
                    "name_zh": i["name_zh"], "name_en": i["name_en"], "price": i["price"],
                    "effective_date": i["effective_date"]})).collect::<Vec<_>>()});
                let mut hist: Vec<Value> = load_json_file("fuel_history.json")
                    .and_then(|v| v.as_array().cloned()).unwrap_or_default();
                let changed = hist.last().map(|h| h["items"] != snap["items"]).unwrap_or(true);
                if changed {
                    hist.push(snap);
                    if hist.len() > 200 {
                        let excess = hist.len() - 200;
                        hist.drain(..excess);
                    }
                    save_json_file("fuel_history.json", &Value::Array(hist.clone()));
                }
                let out = json!({
                    "status": "ok", "fetched_at": now, "items": items,
                    "history": hist, "history_note_zh": "中油僅公布目前牌價，趨勢為本機快照累積，初期點數少屬正常",
                    "history_note_en": "CPC publishes current list prices only; the trend is accumulated local snapshots",
                    "source_zh": "台灣中油主產品牌價（政府資料開放平臺 dataset 6339）",
                    "source_en": "CPC main product list prices (data.gov.tw dataset 6339)",
                    "official_url": "https://www.cpc.com.tw/",
                });
                save_json_file("fuel_cache.json", &out);
                let _ = state;
                out
            }
            Err(_) => fuel_error("parse_error"),
        },
        Ok((code, _)) => fuel_error(&format!("http_{code}")),
        Err(e) => fuel_error(&e),
    }
}

fn fuel_error(err: &str) -> Value {
    // serve labelled stale cache if present; never present it as fresh
    if let Some(mut c) = load_json_file("fuel_cache.json") {
        c["status"] = json!("stale_cache");
        c["error"] = json!(err);
        return c;
    }
    json!({"status": "unknown", "fetched_at": Value::Null, "items": [], "history": [],
           "error": err,
           "source_zh": "台灣中油主產品牌價（政府資料開放平臺 dataset 6339）",
           "source_en": "CPC main product list prices (data.gov.tw dataset 6339)",
           "official_url": "https://www.cpc.com.tw/"})
}

// ---------- MOA agri wholesale ----------

/// Aggregate raw MOA rows into per-item daily volume-weighted average prices.
fn aggregate_agri(rows: &[Value]) -> Vec<Value> {
    // item_id -> date_iso -> (weighted_sum, volume_sum, plain_sum, count, markets set)
    let mut acc: HashMap<&str, HashMap<String, (f64, f64, f64, u64, std::collections::HashSet<String>)>> =
        HashMap::new();
    for r in rows {
        let name = match r["作物名稱"].as_str() {
            Some(n) => n.trim(),
            None => continue,
        };
        let price = r["平均價"].as_f64().unwrap_or(0.0);
        if name.is_empty() || name == "休市" || price <= 0.0 {
            continue;
        }
        let date = match r["交易日期"].as_str().and_then(roc_to_iso) {
            Some(d) => d,
            None => continue,
        };
        let volume = r["交易量"].as_f64().unwrap_or(0.0).max(0.0);
        let market = r["市場名稱"].as_str().unwrap_or("").to_string();
        for (id, _, _, prefix, _) in BASKET {
            if name.starts_with(prefix) {
                let e = acc.entry(id).or_default().entry(date.clone())
                    .or_insert((0.0, 0.0, 0.0, 0, std::collections::HashSet::new()));
                e.0 += price * volume;
                e.1 += volume;
                e.2 += price;
                e.3 += 1;
                if !market.is_empty() {
                    e.4.insert(market.clone());
                }
                break;
            }
        }
    }
    BASKET.iter().map(|(id, zh, en, _, qty)| {
        let mut series: Vec<Value> = Vec::new();
        if let Some(days) = acc.get(id) {
            let mut dates: Vec<&String> = days.keys().collect();
            dates.sort();
            for d in dates {
                let (wsum, vol, psum, cnt, markets) = &days[d];
                let price = if *vol > 0.0 { wsum / vol } else { psum / *cnt as f64 };
                series.push(json!({"date": d, "price": round2(price),
                    "volume_kg": round2(*vol), "rows": cnt, "markets": markets.len()}));
            }
        }
        let latest = series.last().cloned();
        // week-ago: point closest to 7 days before latest, within 5..=10 days
        let mut week_ago: Option<Value> = None;
        if let Some(l) = &latest {
            if let Some(ld) = l["date"].as_str().and_then(parse_iso_date_days) {
                let mut best: Option<(i64, Value)> = None;
                for p in &series {
                    if let Some(pd) = p["date"].as_str().and_then(parse_iso_date_days) {
                        let diff = ld - pd;
                        if (5..=10).contains(&diff) {
                            let score = (diff - 7).abs();
                            if best.as_ref().map(|(s, _)| score < *s).unwrap_or(true) {
                                best = Some((score, p.clone()));
                            }
                        }
                    }
                }
                week_ago = best.map(|(_, v)| v);
            }
        }
        let change_pct = match (&latest, &week_ago) {
            (Some(l), Some(w)) => pct_change(l["price"].as_f64().unwrap_or(0.0),
                                             w["price"].as_f64().unwrap_or(0.0)).map(round2),
            _ => None,
        };
        json!({"id": id, "name_zh": zh, "name_en": en, "unit_zh": "元/公斤（批發）",
               "unit_en": "NT$/kg (wholesale)", "default_qty_kg": qty,
               "series": series, "latest": latest, "week_ago": week_ago,
               "change_pct_week": change_pct})
    }).collect()
}

fn parse_iso_date_days(s: &str) -> Option<i64> {
    let p: Vec<i64> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 {
        return None;
    }
    Some(days_from_civil(p[0], p[1] as u32, p[2] as u32))
}

/// Basket cost series: for each date present, sum qty*price using items that
/// have that date; only dates covering >= 80% of basket items are kept.
fn basket_series(items: &[Value], qtys: &HashMap<String, f64>) -> Vec<Value> {
    let mut by_date: HashMap<String, (f64, usize)> = HashMap::new();
    for it in items {
        let id = it["id"].as_str().unwrap_or("");
        let qty = qtys.get(id).copied().unwrap_or(0.0);
        if qty <= 0.0 {
            continue;
        }
        if let Some(series) = it["series"].as_array() {
            for p in series {
                if let (Some(d), Some(price)) = (p["date"].as_str(), p["price"].as_f64()) {
                    let e = by_date.entry(d.to_string()).or_insert((0.0, 0));
                    e.0 += qty * price;
                    e.1 += 1;
                }
            }
        }
    }
    let need = ((BASKET.len() as f64) * 0.8).ceil() as usize;
    let mut dates: Vec<&String> = by_date.keys().collect();
    dates.sort();
    dates.iter().filter(|d| by_date[d.as_str()].1 >= need)
        .map(|d| json!({"date": d, "cost": round2(by_date[d.as_str()].0),
                        "items_covered": by_date[d.as_str()].1}))
        .collect()
}

fn default_qtys() -> HashMap<String, f64> {
    BASKET.iter().map(|(id, _, _, _, q)| (id.to_string(), *q)).collect()
}

async fn fetch_agri() -> Value {
    let now = now_epoch();
    // 5 windows x 3 days (MOA caps one response at ~9999 rows / ~4 days)
    let mut handles = Vec::new();
    for w in 0..5 {
        let end_off = -(w * 3);
        let start_off = end_off - 2;
        let (_, roc_start) = taipei_date(start_off);
        let (_, roc_end) = taipei_date(end_off);
        let url = format!("{MOA_URL}?StartDate={roc_start}&EndDate={roc_end}");
        handles.push(tokio::spawn(async move { curl_fetch(&url, 30).await }));
    }
    let mut rows: Vec<Value> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for h in handles {
        match h.await {
            Ok(Ok((200, body))) => match serde_json::from_slice::<Value>(&body) {
                Ok(Value::Array(a)) => rows.extend(a),
                _ => errors.push("parse_error".into()),
            },
            Ok(Ok((code, _))) => errors.push(format!("http_{code}")),
            Ok(Err(e)) => errors.push(e),
            Err(e) => errors.push(format!("join_error: {e}")),
        }
    }
    if rows.is_empty() {
        if let Some(mut c) = load_json_file("agri_cache.json") {
            c["status"] = json!("stale_cache");
            c["error"] = json!(errors.join("; "));
            return c;
        }
        return json!({"status": "unknown", "fetched_at": Value::Null, "items": [],
                      "basket_series": [], "error": errors.join("; "),
                      "source_zh": "農業部農產品交易行情（批發市場）",
                      "source_en": "MOA agricultural wholesale market transactions",
                      "official_url": "https://amis.afa.gov.tw/"});
    }
    let items = aggregate_agri(&rows);
    let series = basket_series(&items, &default_qtys());
    let latest_date = items.iter()
        .filter_map(|i| i["latest"]["date"].as_str().map(|s| s.to_string()))
        .max();
    let out = json!({
        "status": if errors.is_empty() { "ok" } else { "partial" },
        "fetched_at": now, "rows_fetched": rows.len(), "latest_date": latest_date,
        "items": items, "basket_series": series,
        "error": if errors.is_empty() { Value::Null } else { json!(errors.join("; ")) },
        "source_zh": "農業部農產品交易行情（批發市場平均價，交易量加權）",
        "source_en": "MOA wholesale market average prices (volume-weighted)",
        "official_url": "https://amis.afa.gov.tw/",
        "note_zh": "批發價非零售價；休市日無交易，序列跳過休市日",
        "note_en": "Wholesale, not retail prices; market-closed days have no trades and are skipped",
    });
    save_json_file("agri_cache.json", &out);
    out
}

// ---------- DGBAS CPI ----------

/// Parse DGBAS CPI XML for selected items; keep last 25 months per item.
/// TYPE 原始值 and 年增率(%) are kept separate (mixing them is a known trap).
fn parse_cpi_xml(xml: &str) -> Vec<Value> {
    // item_id -> period -> (value, yoy)
    let mut acc: HashMap<&str, HashMap<String, (Option<f64>, Option<f64>)>> = HashMap::new();
    for chunk in xml.split("<Obs>").skip(1) {
        let item = match extract_tag(chunk, "Item") {
            Some(s) => s,
            None => continue,
        };
        let id = CPI_ITEMS.iter()
            .find(|(_, _, _, prefix)| item.starts_with(&format!("{prefix}(指數基期")))
            .map(|(id, _, _, _)| *id);
        let id = match id {
            Some(i) => i,
            None => continue,
        };
        let period = match extract_tag(chunk, "TIME_PERIOD") {
            Some(p) if p.len() == 7 => p, // 2026M11
            _ => continue,
        };
        let ty = extract_tag(chunk, "TYPE").unwrap_or_default();
        let val: Option<f64> = extract_tag(chunk, "Item_VALUE")
            .and_then(|s| s.trim().parse().ok());
        let e = acc.entry(id).or_default().entry(period).or_insert((None, None));
        if ty.starts_with("原始值") {
            e.0 = val;
        } else if ty.starts_with("年增率") {
            e.1 = val;
        }
    }
    CPI_ITEMS.iter().map(|(id, zh, en, _)| {
        let mut periods: Vec<String> = acc.get(id).map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        periods.sort();
        if periods.len() > 25 {
            periods = periods.split_off(periods.len() - 25);
        }
        let series: Vec<Value> = periods.iter().map(|p| {
            let (v, yoy) = acc[id][p];
            json!({"period": format!("{}-{}", &p[0..4], &p[5..7]), "value": v, "yoy_pct": yoy})
        }).collect();
        let latest = series.iter().rev().find(|p| p["value"].is_number()).cloned();
        json!({"id": id, "name_zh": zh, "name_en": en, "series": series, "latest": latest})
    }).collect()
}

fn extract_tag(s: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = s.find(&open)? + open.len();
    let end = s[start..].find(&close)? + start;
    Some(s[start..end].to_string())
}

async fn fetch_cpi() -> Value {
    let now = now_epoch();
    match curl_fetch(CPI_URL, 60).await {
        Ok((200, body)) => {
            let xml = String::from_utf8_lossy(&body);
            let items = parse_cpi_xml(&xml);
            let has_data = items.iter().any(|i| i["latest"].is_object());
            if !has_data {
                return cpi_error("parse_empty");
            }
            let latest_period = items.iter()
                .filter_map(|i| i["latest"]["period"].as_str().map(|s| s.to_string()))
                .max();
            let out = json!({
                "status": "ok", "fetched_at": now, "latest_period": latest_period,
                "base_zh": "基期：民國110年=100", "base_en": "Base: 2021=100",
                "items": items,
                "source_zh": "行政院主計總處消費者物價基本分類指數（政府資料開放平臺 dataset 6019）",
                "source_en": "DGBAS consumer price indices by basic group (data.gov.tw dataset 6019)",
                "official_url": "https://www.dgbas.gov.tw/",
            });
            save_json_file("cpi_cache.json", &out);
            out
        }
        Ok((code, _)) => cpi_error(&format!("http_{code}")),
        Err(e) => cpi_error(&e),
    }
}

fn cpi_error(err: &str) -> Value {
    if let Some(mut c) = load_json_file("cpi_cache.json") {
        c["status"] = json!("stale_cache");
        c["error"] = json!(err);
        return c;
    }
    json!({"status": "unknown", "fetched_at": Value::Null, "items": [], "error": err,
           "source_zh": "行政院主計總處消費者物價基本分類指數（政府資料開放平臺 dataset 6019）",
           "source_en": "DGBAS consumer price indices by basic group (data.gov.tw dataset 6019)",
           "official_url": "https://www.dgbas.gov.tw/"})
}

// ---------- state / cache ----------

#[derive(Clone, Serialize, Deserialize)]
struct Alert {
    id: i64,
    item_id: String,
    threshold_pct: f64,
    direction: String, // "rise" | "any"
    created_at: i64,
}

struct AppState {
    fuel: Mutex<Option<(i64, Value)>>,
    agri: Mutex<Option<(i64, Value)>>,
    cpi: Mutex<Option<(i64, Value)>>,
    alerts: Mutex<Vec<Alert>>,
    last_activity: Mutex<Instant>,
}

fn cached(slot: &Mutex<Option<(i64, Value)>>, ttl: i64) -> Option<Value> {
    let c = slot.lock().unwrap();
    match &*c {
        Some((t, v)) if now_epoch() - t < ttl => Some(v.clone()),
        _ => None,
    }
}

/// Warm-start from on-disk parsed cache so socket restarts do not refetch
/// the 16MB CPI XML / multi-MB MOA windows before TTL expiry.
fn warm(slot: &Mutex<Option<(i64, Value)>>, file: &str, ttl: i64) {
    if let Some(v) = load_json_file(file) {
        if let Some(t) = v["fetched_at"].as_i64() {
            if now_epoch() - t < ttl && v["status"] == "ok" {
                *slot.lock().unwrap() = Some((t, v));
            }
        }
    }
}

async fn get_fuel(state: &Arc<AppState>) -> Value {
    if let Some(v) = cached(&state.fuel, FUEL_TTL) {
        return v;
    }
    let v = fetch_fuel(state).await;
    if v["status"] == "ok" {
        *state.fuel.lock().unwrap() = Some((now_epoch(), v.clone()));
    }
    v
}

async fn get_agri(state: &Arc<AppState>) -> Value {
    if let Some(v) = cached(&state.agri, AGRI_TTL) {
        return v;
    }
    let v = fetch_agri().await;
    if v["status"] == "ok" || v["status"] == "partial" {
        *state.agri.lock().unwrap() = Some((now_epoch(), v.clone()));
    }
    v
}

async fn get_cpi(state: &Arc<AppState>) -> Value {
    if let Some(v) = cached(&state.cpi, CPI_TTL) {
        return v;
    }
    let v = fetch_cpi().await;
    if v["status"] == "ok" {
        *state.cpi.lock().unwrap() = Some((now_epoch(), v.clone()));
    }
    v
}

fn sources_json() -> Value {
    json!([
        {"id": "cpc_fuel", "connected": true,
         "name_zh": "中油主產品牌價", "name_en": "CPC fuel list prices",
         "url": CPC_URL, "official_url": "https://www.cpc.com.tw/",
         "detail_zh": "免金鑰 JSON，目前牌價；無歷史序列，趨勢靠本機快照",
         "detail_en": "Keyless JSON, current list prices only; trend from local snapshots"},
        {"id": "moa_agri", "connected": true,
         "name_zh": "農業部農產品批發交易行情", "name_en": "MOA wholesale produce prices",
         "url": MOA_URL, "official_url": "https://amis.afa.gov.tw/",
         "detail_zh": "免金鑰 JSON，批發平均價（元/公斤）；單次上限約9999列，以3天一窗抓近15天",
         "detail_en": "Keyless JSON, wholesale average NT$/kg; ~9999-row cap, fetched in 3-day windows over 15 days"},
        {"id": "dgbas_cpi", "connected": true,
         "name_zh": "主計總處消費者物價指數 CPI", "name_en": "DGBAS consumer price index",
         "url": CPI_URL, "official_url": "https://www.dgbas.gov.tw/",
         "detail_zh": "免金鑰 XML（約15.8MB），月資料，基期民國110年=100，快取12小時",
         "detail_en": "Keyless XML (~15.8MB), monthly, base 2021=100, cached 12h"},
        {"id": "eggs_livestock_retail", "connected": false,
         "name_zh": "雞蛋／畜產零售價", "name_en": "Egg and livestock retail prices",
         "url": Value::Null, "official_url": "https://www.moa.gov.tw/",
         "detail_zh": "未串接：探測時未找到穩定免金鑰機器可讀來源，僅提供官方連結，不假造數值",
         "detail_en": "Not connected: no stable keyless machine-readable source found when probed; official link only, no fabricated values"},
        {"id": "electricity_water_tariff", "connected": false,
         "name_zh": "台電電價／自來水水價", "name_en": "Electricity and water tariffs",
         "url": Value::Null, "official_url": "https://www.taipower.com.tw/",
         "detail_zh": "未串接：費率表非即時序列，CPI 電費/水電燃氣指數已涵蓋其物價影響；官方費率請見台電/台水",
         "detail_en": "Not connected: tariff tables are not a live series; CPI electricity/utilities indices cover the price impact. See Taipower/Taiwan Water for official tariffs"},
    ])
}

fn evaluate_alert(alert: &Alert, agri: &Value) -> Value {
    let item = agri["items"].as_array()
        .and_then(|a| a.iter().find(|i| i["id"] == alert.item_id));
    let change = item.and_then(|i| i["change_pct_week"].as_f64());
    let status = match change {
        None => "unknown", // cannot judge is never "not triggered"
        Some(c) => {
            let hit = if alert.direction == "any" {
                c.abs() >= alert.threshold_pct
            } else {
                c >= alert.threshold_pct
            };
            if hit { "triggered" } else { "not_triggered" }
        }
    };
    json!({"id": alert.id, "item_id": alert.item_id,
           "name_zh": item.map(|i| i["name_zh"].clone()).unwrap_or(Value::Null),
           "name_en": item.map(|i| i["name_en"].clone()).unwrap_or(Value::Null),
           "threshold_pct": alert.threshold_pct, "direction": alert.direction,
           "created_at": alert.created_at, "change_pct_week": change, "status": status,
           "demo_zh": "本機 demo 訂閱，非官方通知服務",
           "demo_en": "Local demo subscription, not an official notification service"})
}

async fn api_overview(State(state): State<Arc<AppState>>) -> Json<Value> {
    let (fuel, agri, cpi) = tokio::join!(get_fuel(&state), get_agri(&state), get_cpi(&state));
    let alerts: Vec<Value> = state.alerts.lock().unwrap().iter()
        .map(|a| evaluate_alert(a, &agri)).collect();
    Json(json!({
        "generated_at": now_epoch(),
        "fuel": fuel, "agri": agri, "cpi": cpi, "alerts": alerts,
        "sources": sources_json(),
        "disclaimer_zh": "非官方工具；無法判讀不代表價格未變，正式數值以中油、農業部、主計總處公布為準。批發價非零售價，籃子為 demo 估算。",
        "disclaimer_en": "Unofficial tool; unknown does not mean prices are unchanged. Official CPC, MOA and DGBAS publications prevail. Wholesale is not retail; the basket is a demo estimate.",
    }))
}

async fn api_fuel(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(get_fuel(&state).await)
}

async fn api_agri(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(get_agri(&state).await)
}

async fn api_cpi(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(get_cpi(&state).await)
}

async fn api_sources() -> Json<Value> {
    Json(json!({"sources": sources_json()}))
}

async fn api_basket(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Json<Value> {
    let agri = get_agri(&state).await;
    let mut qtys = default_qtys();
    for (id, _, _, _, _) in BASKET {
        if let Some(v) = q.get(&format!("qty_{id}")).and_then(|s| s.parse::<f64>().ok()) {
            if v >= 0.0 && v <= 1000.0 {
                qtys.insert(id.to_string(), v);
            }
        }
    }
    let items = agri["items"].as_array().cloned().unwrap_or_default();
    let series = basket_series(&items, &qtys);
    let latest = series.last().cloned();
    let mut week_ago: Option<Value> = None;
    if let Some(l) = &latest {
        if let Some(ld) = l["date"].as_str().and_then(parse_iso_date_days) {
            let mut best: Option<(i64, Value)> = None;
            for p in &series {
                if let Some(pd) = p["date"].as_str().and_then(parse_iso_date_days) {
                    let diff = ld - pd;
                    if (5..=10).contains(&diff) {
                        let score = (diff - 7).abs();
                        if best.as_ref().map(|(s, _)| score < *s).unwrap_or(true) {
                            best = Some((score, p.clone()));
                        }
                    }
                }
            }
            week_ago = best.map(|(_, v)| v);
        }
    }
    let change_pct = match (&latest, &week_ago) {
        (Some(l), Some(w)) => pct_change(l["cost"].as_f64().unwrap_or(0.0),
                                         w["cost"].as_f64().unwrap_or(0.0)).map(round2),
        _ => None,
    };
    Json(json!({
        "demo": true,
        "demo_zh": "民生籃子 demo 估算：以批發平均價乘自訂公斤數，非超市零售總價",
        "demo_en": "Living basket demo estimate: wholesale average prices times your kilograms, not a supermarket retail total",
        "quantities_kg": qtys, "series": series,
        "latest": latest, "week_ago": week_ago, "change_pct_week": change_pct,
        "agri_status": agri["status"], "agri_latest_date": agri["latest_date"],
    }))
}

async fn api_alerts_list(State(state): State<Arc<AppState>>) -> Json<Value> {
    let agri = get_agri(&state).await;
    let alerts: Vec<Value> = state.alerts.lock().unwrap().iter()
        .map(|a| evaluate_alert(a, &agri)).collect();
    Json(json!({"alerts": alerts,
                "demo_zh": "漲幅警示 demo：本機訂閱、本機判讀，未連接任何官方通知",
                "demo_en": "Price-rise alert demo: local subscription and local evaluation, no official notification connected"}))
}

#[derive(Deserialize)]
struct AlertReq {
    item_id: String,
    threshold_pct: f64,
    direction: Option<String>,
}

async fn api_alerts_create(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AlertReq>,
) -> Response {
    if !BASKET.iter().any(|(id, _, _, _, _)| *id == req.item_id)
        || !(0.0..=1000.0).contains(&req.threshold_pct)
    {
        return (axum::http::StatusCode::BAD_REQUEST,
                Json(json!({"error": "invalid item_id or threshold_pct"}))).into_response();
    }
    let alert = Alert {
        id: now_epoch(),
        item_id: req.item_id,
        threshold_pct: req.threshold_pct,
        direction: if req.direction.as_deref() == Some("any") { "any".into() } else { "rise".into() },
        created_at: now_epoch(),
    };
    {
        let mut alerts = state.alerts.lock().unwrap();
        alerts.push(alert.clone());
        if alerts.len() > 100 {
            let excess = alerts.len() - 100;
            alerts.drain(..excess);
        }
        save_json_file("alerts.json", &serde_json::to_value(&*alerts).unwrap_or(json!([])));
    }
    let agri = get_agri(&state).await;
    Json(json!({"alert": evaluate_alert(&alert, &agri)})).into_response()
}

#[derive(Deserialize)]
struct AlertDeleteReq {
    id: i64,
}

async fn api_alerts_delete(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AlertDeleteReq>,
) -> Json<Value> {
    let mut alerts = state.alerts.lock().unwrap();
    let before = alerts.len();
    alerts.retain(|a| a.id != req.id);
    save_json_file("alerts.json", &serde_json::to_value(&*alerts).unwrap_or(json!([])));
    Json(json!({"deleted": before - alerts.len()}))
}

async fn api_export_csv(State(state): State<Arc<AppState>>) -> Response {
    let (fuel, agri, cpi) = tokio::join!(get_fuel(&state), get_agri(&state), get_cpi(&state));
    let mut out = String::from("dataset,item_zh,item_en,date,value,unit,change_pct\n");
    if let Some(items) = fuel["items"].as_array() {
        for i in items {
            out.push_str(&format!("cpc_fuel,{},{},{},{},{},\n",
                csv_escape(i["name_zh"].as_str().unwrap_or("")),
                csv_escape(i["name_en"].as_str().unwrap_or("")),
                i["effective_date"].as_str().unwrap_or(""),
                i["price"].as_f64().map(|v| v.to_string()).unwrap_or_default(),
                csv_escape(i["unit_en"].as_str().unwrap_or(""))));
        }
    }
    if let Some(items) = agri["items"].as_array() {
        for i in items {
            if let Some(series) = i["series"].as_array() {
                for p in series {
                    out.push_str(&format!("moa_wholesale,{},{},{},{},NT$/kg,\n",
                        csv_escape(i["name_zh"].as_str().unwrap_or("")),
                        csv_escape(i["name_en"].as_str().unwrap_or("")),
                        p["date"].as_str().unwrap_or(""),
                        p["price"].as_f64().map(|v| v.to_string()).unwrap_or_default()));
                }
            }
        }
    }
    if let Some(items) = cpi["items"].as_array() {
        for i in items {
            if let Some(series) = i["series"].as_array() {
                for p in series {
                    out.push_str(&format!("dgbas_cpi,{},{},{},{},index_2021=100,{}\n",
                        csv_escape(i["name_zh"].as_str().unwrap_or("")),
                        csv_escape(i["name_en"].as_str().unwrap_or("")),
                        p["period"].as_str().unwrap_or(""),
                        p["value"].as_f64().map(|v| v.to_string()).unwrap_or_default(),
                        p["yoy_pct"].as_f64().map(|v| v.to_string()).unwrap_or_default()));
                }
            }
        }
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response()
}

async fn healthz() -> Json<Value> {
    Json(json!({"status": "ok", "service": "taiwan-living-prices",
                "version": env!("CARGO_PKG_VERSION")}))
}

async fn index() -> Html<&'static str> {
    Html(INDEX)
}


// ---- Batch B flagship rollout: local AI gate + evidence ----
fn ai_gate_b() -> &'static std::sync::atomic::AtomicBool {
    static GATE: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    GATE.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("AI_ENABLED").map(|v| v.trim() != "0").unwrap_or(true)))
}
fn ai_enabled_b() -> bool { ai_gate_b().load(std::sync::atomic::Ordering::Relaxed) }
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(true, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(false, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(false, "127.0.0.1:11434"))
}
async fn ai_task_h(axum::Json(req): axum::Json<serde_json::Value>) -> axum::Json<serde_json::Value> {
    let enabled = ai_enabled_b();
    axum::Json(tokio::task::spawn_blocking(move || {
        ai_feature::run_task(enabled, &req, "fuel, agricultural wholesale and CPI prices; unconnected items are flagged", "127.0.0.1:11434")
    }).await.unwrap_or_else(|_| serde_json::json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    axum::Json(serde_json::json!({
        "service": "taiwan-living-prices",
        "evidence_status": "partial",
        "provenance_zh": "資料來源清單見 README.md 與 docs/API.md；本服務未儲存逐筆來源紀錄，未記錄者為 cannot_judge，不代表安全/正常/合格",
        "provenance_en": "Sources are listed in README.md and docs/API.md; per-record provenance is not stored by this service and unrecorded provenance is cannot_judge, never safe",
        "per_record_provenance": "cannot_judge",
        "ai_status_endpoint": "/api/ai/status",
        "generated_at_unix": now
    }))
}

#[tokio::main]
async fn main() {
    let alerts: Vec<Alert> = load_json_file("alerts.json")
        .and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let state = Arc::new(AppState {
        fuel: Mutex::new(None),
        agri: Mutex::new(None),
        cpi: Mutex::new(None),
        alerts: Mutex::new(alerts),
        last_activity: Mutex::new(Instant::now()),
    });
    warm(&state.fuel, "fuel_cache.json", FUEL_TTL);
    warm(&state.agri, "agri_cache.json", AGRI_TTL);
    warm(&state.cpi, "cpi_cache.json", CPI_TTL);
    let activity_state = state.clone();
    let app = Router::new()
        .route("/", get(index))
        .route("/api/ai/status", axum::routing::get(ai_status_h))
        .route("/api/ai/start", axum::routing::post(ai_start_h))
        .route("/api/ai/stop", axum::routing::post(ai_stop_h))
        .route("/api/ai/task", axum::routing::post(ai_task_h))
        .route("/api/evidence", axum::routing::get(evidence_h))
        .route("/healthz", get(healthz))
        .route("/api/overview", get(api_overview))
        .route("/api/fuel", get(api_fuel))
        .route("/api/agri", get(api_agri))
        .route("/api/cpi", get(api_cpi))
        .route("/api/sources", get(api_sources))
        .route("/api/basket", get(api_basket))
        .route("/api/alerts", get(api_alerts_list).post(api_alerts_create))
        .route("/api/alerts/delete", post(api_alerts_delete))
        .route("/api/export.csv", get(api_export_csv))
        .layer(axum::middleware::from_fn(move |req: axum::extract::Request, next: axum::middleware::Next| {
            let st = activity_state.clone();
            async move {
                *st.last_activity.lock().unwrap() = Instant::now();
                next.run(req).await
            }
        }))
        .with_state(state.clone());

    // systemd socket activation (fd 3) or direct bind 127.0.0.1:8929
    let addr = service_core::bind_from_env(8929);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    eprintln!("taiwan-living-prices listening on {:?}", listener.local_addr());

    let idle_secs: u64 = std::env::var("IDLE_TIMEOUT_SECS").ok()
        .and_then(|s| s.parse().ok()).unwrap_or(600);
    if idle_secs > 0 {
        let st = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                if st.last_activity.lock().unwrap().elapsed() > Duration::from_secs(idle_secs) {
                    eprintln!("idle {idle_secs}s, exiting for socket activation");
                    std::process::exit(0);
                }
            }
        });
    }
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roc_dates() {
        assert_eq!(roc_to_iso("115.12.26").as_deref(), Some("2026-12-26"));
        assert_eq!(roc_to_iso("115.13.01"), None);
        assert_eq!(roc_to_iso("garbage"), None);
        assert_eq!(roc_compact_to_iso("1151221").as_deref(), Some("2026-12-21"));
        assert_eq!(roc_compact_to_iso("1151321"), None);
        let (y, m, d) = civil_from_days(days_from_civil(2026, 12, 26));
        assert_eq!((y, m, d), (2026, 12, 26));
    }

    #[test]
    fn pct_change_unknown_never_zero() {
        assert_eq!(pct_change(110.0, 100.0), Some(10.0));
        assert_eq!(pct_change(100.0, 0.0), None);
        assert_eq!(pct_change(f64::NAN, 100.0), None);
    }

    #[test]
    fn cpc_parse_sample() {
        let v = json!([{"產品名稱": "95無鉛汽油", "參考牌價_金額": 32.7,
                        "計價單位": "元/ 公升", "型別名稱": "汽柴油零售",
                        "產品編號": "113F 1209500", "牌價生效日期": "1151221"},
                       {"產品名稱": "", "參考牌價_金額": 1.0}]);
        let items = parse_cpc(&v);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["name_en"], "95 unleaded gasoline");
        assert_eq!(items[0]["effective_date"], "2026-12-21");
        assert_eq!(items[0]["unit_en"], "NT$/litre");
    }

    #[test]
    fn agri_weighted_and_rest_excluded() {
        let rows = vec![
            json!({"交易日期": "115.12.19", "作物名稱": "甘藍-初秋", "市場名稱": "台北一",
                   "平均價": 10.0, "交易量": 100.0}),
            json!({"交易日期": "115.12.19", "作物名稱": "甘藍-改良種", "市場名稱": "台中市",
                   "平均價": 20.0, "交易量": 300.0}),
            json!({"交易日期": "115.12.26", "作物名稱": "休市", "市場名稱": "台北市場",
                   "平均價": 0.0, "交易量": 0.0}),
            json!({"交易日期": "115.12.26", "作物名稱": null, "市場名稱": "台北一",
                   "平均價": 5.0, "交易量": 10.0}),
            json!({"交易日期": "115.12.26", "作物名稱": "甘藍-初秋", "市場名稱": "台北一",
                   "平均價": 22.0, "交易量": 50.0}),
        ];
        let items = aggregate_agri(&rows);
        let cabbage = &items[0];
        // weighted: (10*100+20*300)/400 = 17.5 ; latest 22 -> +25.71% vs 7 days ago
        assert_eq!(cabbage["series"][0]["price"], 17.5);
        assert_eq!(cabbage["latest"]["date"], "2026-12-26");
        assert_eq!(cabbage["change_pct_week"], 25.71);
        // item with no data: latest null, change null (unknown, never 0)
        assert!(items[1]["latest"].is_null());
        assert!(items[1]["change_pct_week"].is_null());
    }

    #[test]
    fn cpi_xml_value_and_yoy_separate() {
        let xml = r#"<DataSet>
<Obs><Item>總指數(指數基期：民國110年=100)</Item><TIME_PERIOD>2026M11</TIME_PERIOD><FREQ>M</FREQ><TYPE>原始值</TYPE>
<Item_VALUE>112.95</Item_VALUE></Obs>
<Obs><Item>總指數(指數基期：民國110年=100)</Item><TIME_PERIOD>2026M11</TIME_PERIOD><FREQ>M</FREQ><TYPE>年增率(%)</TYPE>
<Item_VALUE>2.53</Item_VALUE></Obs>
<Obs><Item>7.蔬菜(指數基期：民國110年=100)</Item><TIME_PERIOD>2026M11</TIME_PERIOD><FREQ>M</FREQ><TYPE>原始值</TYPE>
<Item_VALUE>127.56</Item_VALUE></Obs></DataSet>"#;
        let items = parse_cpi_xml(xml);
        assert_eq!(items[0]["latest"]["period"], "2026-11");
        assert_eq!(items[0]["latest"]["value"], 112.95);
        assert_eq!(items[0]["latest"]["yoy_pct"], 2.53);
        let veg = items.iter().find(|i| i["id"] == "vegetables").unwrap();
        assert_eq!(veg["latest"]["value"], 127.56);
    }

    #[test]
    fn basket_series_coverage_gate() {
        let items = aggregate_agri(&[]);
        // no data -> empty series, never a fabricated zero cost
        assert!(basket_series(&items, &default_qtys()).is_empty());
    }

    #[test]
    fn alert_unknown_never_not_triggered() {
        let alert = Alert { id: 1, item_id: "cabbage".into(), threshold_pct: 10.0,
                            direction: "rise".into(), created_at: 0 };
        let agri = json!({"items": [{"id": "cabbage", "name_zh": "甘藍",
                                     "name_en": "Cabbage", "change_pct_week": null}]});
        assert_eq!(evaluate_alert(&alert, &agri)["status"], "unknown");
        let agri2 = json!({"items": [{"id": "cabbage", "name_zh": "甘藍",
                                      "name_en": "Cabbage", "change_pct_week": 12.5}]});
        assert_eq!(evaluate_alert(&alert, &agri2)["status"], "triggered");
        let agri3 = json!({"items": [{"id": "cabbage", "name_zh": "甘藍",
                                      "name_en": "Cabbage", "change_pct_week": 3.0}]});
        assert_eq!(evaluate_alert(&alert, &agri3)["status"], "not_triggered");
    }

    #[test]
    fn csv_escape_quotes() {
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("plain"), "plain");
    }
}
