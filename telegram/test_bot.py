import unittest, bot


class T(unittest.TestCase):
    def test_fmt_unknown(self):
        s = bot.fmt_agri({"latest_date": None, "items": [
            {"name_zh": "甘藍", "latest": None, "change_pct_week": None}]})
        self.assertIn("無法判讀", s)

    def test_fmt_fuel_litre_only(self):
        s = bot.fmt_fuel({"items": [
            {"name_zh": "95無鉛汽油", "price": 32.7, "unit_zh": "元/ 公升",
             "effective_date": "2026-12-21"},
            {"name_zh": "海運輕柴油", "price": 29900.0, "unit_zh": "元/ 公秉",
             "effective_date": "2026-12-21"}]})
        self.assertIn("95無鉛汽油", s)
        self.assertNotIn("海運輕柴油", s)

    def test_alert_dedupe_and_unknown(self):
        st = {"subs": {}, "alerted": {}}
        bot.api = lambda path, method="GET": {"items": [
            {"id": "cabbage", "name_zh": "甘藍", "change_pct_week": 12.5},
            {"id": "banana", "name_zh": "香蕉", "change_pct_week": None}]}
        self.assertEqual(len(bot.check_alerts(st, 10)), 1)
        self.assertEqual(len(bot.check_alerts(st, 10)), 0)


if __name__ == "__main__":
    unittest.main()
