#!/usr/bin/env python3
"""taiwan-living-prices Telegram query/push example. Creator: HHHuang. MIT.

Token only from TELEGRAM_BOT_TOKEN env; chat whitelist TELEGRAM_ALLOWED_CHAT_IDS.
Commands: /prices /fuel /agri /cpi /basket /subscribe /id
Subscription push: polls /api/agri, notifies when an item's weekly change
crosses ALERT_THRESHOLD_PCT (default 10) upward (deduped, baseline at
subscribe time, no backfill). Unknown change never notifies and is never
reported as "not triggered". Not connected by default; run with your own
BotFather token to verify.
"""
import json, os, sys, time, urllib.request

BASE = os.environ.get("LIVING_PRICES_BASE", "http://127.0.0.1:8929")
STATE = os.path.join(os.path.dirname(__file__), ".state.json")
THRESHOLD = float(os.environ.get("ALERT_THRESHOLD_PCT", "10"))


def api(path, method="GET"):
    req = urllib.request.Request(BASE + path, method=method)
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def _pct(v):
    return "無法判讀" if v is None else f"{v:+.2f}%"


def fmt_fuel(j):
    lines = ["中油牌價（目前牌價，非官方工具）："]
    for i in j.get("items", []):
        if "公升" in (i.get("unit_zh") or ""):
            lines.append(f"- {i['name_zh']}: {i['price']} {i['unit_zh']}"
                         f"（生效 {i.get('effective_date') or '無法判讀'}）")
    if len(lines) == 1:
        lines.append("無資料（無法判讀，不代表價格未變）")
    return "\n".join(lines)


def fmt_agri(j):
    lines = [f"農產品批發價（農業部，最新 {j.get('latest_date') or '無法判讀'}，"
             "批發非零售）："]
    for i in j.get("items", []):
        latest = i.get("latest") or {}
        price = latest.get("price")
        lines.append(f"- {i['name_zh']}: "
                     f"{price if price is not None else '無法判讀'} 元/公斤，"
                     f"本週 {_pct(i.get('change_pct_week'))}")
    return "\n".join(lines)


def fmt_cpi(j):
    lines = ["CPI（主計總處，基期民國110年=100）："]
    for i in j.get("items", []):
        latest = i.get("latest") or {}
        lines.append(f"- {i['name_zh']}: {latest.get('value', '無法判讀')}"
                     f"（{latest.get('period', '?')}，年增率 "
                     f"{_pct(latest.get('yoy_pct'))}）")
    return "\n".join(lines)


def fmt_basket(j):
    latest, week = j.get("latest"), j.get("week_ago")
    if not latest:
        return "民生籃子 demo：無資料（無法判讀）"
    return (f"民生籃子 demo 估算（批發價，非零售總價）：NT$ {latest['cost']}"
            f"（{latest['date']}），約一週前 "
            f"{('NT$ ' + str(week['cost'])) if week else '無法判讀'}，"
            f"本週 {_pct(j.get('change_pct_week'))}")


def load_state():
    try:
        return json.load(open(STATE))
    except Exception:
        return {"subs": {}, "alerted": {}}


def save_state(st):
    json.dump(st, open(STATE, "w"))


def check_alerts(st, threshold=THRESHOLD):
    """Return messages for items newly crossing the weekly-rise threshold."""
    j = api("/api/agri")
    msgs = []
    for i in j.get("items", []):
        change = i.get("change_pct_week")
        if change is None:
            continue  # unknown: never notify, never clear state
        over = change >= threshold
        was = st["alerted"].get(i["id"], False)
        if over and not was:
            msgs.append(f"⚠ 民生物價警示（demo）：{i['name_zh']} 本週 "
                        f"{change:+.2f}%（門檻 {threshold}%），批發價非零售價")
        st["alerted"][i["id"]] = over
    return msgs


def tg(token, method, payload):
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/{method}",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def main():
    if "--self-test" in sys.argv:
        assert "無法判讀" in fmt_agri({"latest_date": None, "items": [
            {"name_zh": "甘藍", "latest": None, "change_pct_week": None}]})
        print("self-test ok"); return
    if "--dry-run" in sys.argv:
        print(fmt_fuel(api("/api/fuel")))
        print(fmt_agri(api("/api/agri")))
        print(fmt_cpi(api("/api/cpi")))
        print(fmt_basket(api("/api/basket")))
        return
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    allowed = {x.strip() for x in os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "").split(",") if x.strip()}
    if not token:
        sys.exit("Set TELEGRAM_BOT_TOKEN (env only, never commit)")
    st = load_state()
    offset = 0
    last_check = 0
    while True:
        try:
            updates = tg(token, "getUpdates", {"offset": offset, "timeout": 25}).get("result", [])
            for u in updates:
                offset = u["update_id"] + 1
                msg = u.get("message") or {}
                chat = str((msg.get("chat") or {}).get("id", ""))
                text = (msg.get("text") or "").strip()
                if chat not in allowed:
                    if text.startswith("/id"):
                        tg(token, "sendMessage", {"chat_id": chat, "text": f"chat_id={chat}"})
                    continue
                if text.startswith("/prices"):
                    reply = fmt_fuel(api("/api/fuel")) + "\n\n" + fmt_agri(api("/api/agri"))
                elif text.startswith("/fuel"):
                    reply = fmt_fuel(api("/api/fuel"))
                elif text.startswith("/agri"):
                    reply = fmt_agri(api("/api/agri"))
                elif text.startswith("/cpi"):
                    reply = fmt_cpi(api("/api/cpi"))
                elif text.startswith("/basket"):
                    reply = fmt_basket(api("/api/basket"))
                elif text.startswith("/subscribe"):
                    st["subs"][chat] = True
                    check_alerts(st)  # baseline, no backfill
                    save_state(st)
                    reply = f"已訂閱民生物價漲幅警示 demo（本週漲幅 ≥ {THRESHOLD}% 時通知）。"
                elif text.startswith("/id"):
                    reply = f"chat_id={chat}"
                else:
                    reply = "指令：/prices /fuel /agri /cpi /basket /subscribe /id"
                tg(token, "sendMessage", {"chat_id": chat, "text": reply})
            if time.time() - last_check > 3600 and st["subs"]:
                last_check = time.time()
                for m in check_alerts(st):
                    for chat in st["subs"]:
                        tg(token, "sendMessage", {"chat_id": chat, "text": m})
                save_state(st)
        except Exception as e:
            print("error:", e, file=sys.stderr)
            time.sleep(5)


if __name__ == "__main__":
    main()
