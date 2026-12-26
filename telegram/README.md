# Telegram 範例 / Telegram example

查詢與漲幅推播範例，未預先連接 Telegram；以自己的 BotFather token 啟動驗證。
Query/push example, not pre-connected; run with your own BotFather token.

```bash
export TELEGRAM_BOT_TOKEN=你的token
export TELEGRAM_ALLOWED_CHAT_IDS=123456  # whitelist; unauthorized only /id
export ALERT_THRESHOLD_PCT=10            # weekly-rise threshold %
python3 telegram/bot.py --dry-run        # test against local API
python3 telegram/bot.py
```

指令 / Commands: `/prices` `/fuel` `/agri` `/cpi` `/basket` `/subscribe` `/id`
訂閱推播：品項本週漲幅跨越門檻時通知，去重、訂閱時建立基準不補送舊訊息；
資料不足（無法判讀）不通知、也不清除狀態。
Push: notify when an item's weekly change crosses the threshold, deduped,
baseline at subscribe; unknown data never notifies.
