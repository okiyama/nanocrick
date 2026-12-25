import struct, unittest
from model import *

H = 3_600_000_000_000


class T(unittest.TestCase):
    def setUp(self):
        self.m = Model()
        self.t0 = self.m.START
        self.open(0, 50000)

    def open(self, a, limit, cd=1):
        self.m.push(rec(self.t0 - H, 1, 1 + a, limit, bytes([cd])))

    def leg(self, cat, n, x, answer=0, a=0, issuer=None, ts=None, tail=b""):
        h = self.m.appr(a, n)
        issuer = 1 + a % self.m.I if issuer is None else issuer
        pl = struct.pack("<IIIHH", 1 + a, h, 77, 5411, issuer)
        if cat in (2, 3):
            pl += struct.pack("<I", answer)
        pl += tail
        return self.m.push(rec(ts or self.t0 + H, cat, 1 + a if cat == 2 else h, x, pl))

    def dec(self, n, x, answer=9000, **k): return self.leg(2, n, x, answer, **k)
    def rcd(self, n, x, **k): return self.leg(3, n, x, **k)
    def clr(self, n, x, **k): return self.leg(4, n, x, **k)
    def adv(self, n, x, **k): return self.leg(6, n, x, **k)
    def tk(self, h): self.m.push(tick(self.t0 + h * H))
    def si(self): return (self.m.g(1, 32, 4), self.m.g(1, 36, 2), self.m.g(1, 38, 1))
    def code(self, i): return (self.m.g(1, 16, 8) >> 4 * i) & 15
    def ap(self, n):
        h = self.m.appr(0, n)
        g = self.m.g
        return (g(h, 0, 1), g(h, 48, 1), g(h, 49, 1), g(h, 50, 1), g(h, 52, 4), g(h, 56, 4))
    def hold(self): return self.m.g(self.m.ledger(0), 8, 8)

    def test_01_late_approve(self):
        self.dec(0, 100)
        self.assertEqual((self.code(0), self.si(), len(self.m.egress)), (5, (100, 1, 1), 1))
        self.assertEqual(self.m.g(1, 28, 4), 0)
    def test_02_timer_equal_in_time(self):
        self.dec(0, 100, 2000); self.assertEqual((self.code(0), self.si()), (1, (0, 1, 0)))
    def test_03_timer_plus_one(self):
        self.dec(0, 100, 2001); self.assertEqual(self.code(0), 5)
    def test_04_never(self):
        self.dec(0, 100, NEVER); self.assertEqual(self.code(0), 5)
    def test_05_max_equal(self):
        self.dec(0, 20000); self.dec(1, 20001)
        self.assertEqual((self.code(0), self.code(1), self.si()), (5, 6, (20000, 2, 1)))
    def test_06_day_sum(self):
        for n, x in enumerate((20000, 20000, 10001, 10000)):
            self.dec(n, x)
        self.assertEqual([self.code(i) for i in range(4)], [5, 5, 6, 5])
    def test_07_day_count(self):
        m = Model(N=8, DCOUNT=2); m.push(rec(self.t0 - H, 1, 1, 50000, b"\1")); self.m = m
        for n in range(3):
            self.dec(n, 1)
        self.assertEqual([self.code(i) for i in range(3)], [5, 5, 6])
    def test_08_behind_network_next(self):
        self.dec(2, 100, 0); self.dec(1, 100)
        self.assertEqual((self.code(1), self.code(2), self.si()), (6, 1, (0, 3, 0)))
    def test_09_no_route_late(self):
        self.dec(0, 100, issuer=2); self.assertEqual((self.code(0), self.si()), (4, (0, 1, 0)))
    def test_10_not_open_late_approves(self):
        self.dec(0, 100, a=1); self.assertEqual(len(self.m.egress), 1)
    def test_11_over_credit_late_approves(self):
        self.dec(0, 20000, 0); m = Model(); self.m = m
        self.open(0, 1); self.dec(0, 100); self.assertEqual(self.code(0), 5)
    def test_12_repeat_unchanged(self):
        self.dec(0, 100); before = self.m.slot(1); self.dec(0, 100); self.dec(0, 100, 0)
        self.assertEqual((self.m.slot(1), len(self.m.egress)), (before, 1))
    def test_13_beyond_log(self):
        m = Model(N=32); self.m = m; self.open(0, 50000); self.dec(20, 100)
        self.assertEqual((self.m.g(1, 4, 2), self.si(), self.m.egress), (21, (100, 21, 1), []))
        self.rcd(20, 100); self.adv(20, 100); self.tk(1)
        self.assertEqual(self.ap(20)[1:3], (3, 15))
    def test_14_advised_opens(self):
        self.dec(0, 100); self.rcd(0, 100); self.adv(0, 55); self.tk(1)
        self.assertEqual((self.ap(0), self.hold()), ((5, 1, 5, 0, 100, 0), 100))
    def test_15_unadvised_waits(self):
        self.dec(0, 100); self.rcd(0, 100); self.tk(1)
        self.assertEqual((self.ap(0)[1], self.hold()), (0, 0))
        self.assertEqual(self.m.g(self.m.appr(0, 0), 60, 4), 0)
        self.adv(0, 100); self.tk(2); self.assertEqual((self.ap(0)[1], self.hold()), (1, 100))
    def test_16_unadvised_clearing(self):
        self.dec(0, 100); self.rcd(0, 100); self.clr(0, 90); self.tk(1)
        self.assertEqual(self.ap(0), (3, 2, 5, 1, 0, 90))
    def test_17_advised_over_cleared(self):
        self.dec(0, 100); self.rcd(0, 100); self.adv(0, 100); self.clr(0, 120); self.tk(1)
        self.assertEqual((self.ap(0), self.hold()), ((7, 2, 5, 2, 0, 120), 0))
    def test_18_advised_no_record(self):
        self.dec(0, 100); self.adv(0, 100); self.tk(1)
        self.assertEqual(self.ap(0)[:2], (4, 0))
    def test_19_standin_decline_advised(self):
        self.dec(0, 30000); self.rcd(0, 30000); self.adv(0, 30000); self.tk(1)
        self.assertEqual((self.ap(0)[1:3], self.hold()), ((3, 6), 0))
    def test_20_late_advice_after_cleared(self):
        self.dec(0, 100); self.rcd(0, 100); self.clr(0, 100); self.tk(1)
        s = self.ap(0); self.adv(0, 100); self.tk(2)
        self.assertEqual(self.ap(0)[1:], s[1:])
    def test_21_advice_unknown_slot(self):
        self.assertEqual(self.adv(3, 5), ("ok", None)); self.assertEqual(self.ap(3)[0], 4)
    def test_22_advice_payload_80(self):
        self.assertEqual(self.adv(0, 5, tail=b"\1"), ("dlq", 11))
    def test_23_clearing_payload_80(self):
        self.assertEqual(self.clr(0, 5, tail=b"\1"), ("dlq", 11))
    def test_24_decide_payload_84(self):
        self.assertEqual(self.dec(0, 5, tail=b"\1"), ("dlq", 11))
    def test_25_r3_rejects(self):
        self.m = Model(R=3)
        self.assertEqual(self.dec(0, 5, 1), ("dlq", 11)); self.assertEqual(self.adv(0, 5), ("dlq", 11))
        self.dec(0, 5, 0); self.assertEqual(self.si(), (0, 0, 0))
    def test_26_reset_on_day(self):
        self.dec(0, 100); self.tk(0); self.tk(23)
        self.assertEqual(self.si(), (100, 1, 1))
        self.tk(24); self.assertEqual(self.si(), (0, 1, 0))
    def test_27_ignored_tick_keeps(self):
        self.tk(1); self.dec(0, 100); self.tk(1); self.assertEqual(self.si(), (100, 1, 1))
    def test_28_recon_ignores_5(self):
        self.dec(0, 100); self.rcd(0, 100); self.tk(1); self.assertEqual(self.m.g(0, 28, 4), 0)
    def test_29_status0_hold_negative_otb(self):
        self.dec(0, 100, a=1); self.rcd(0, 100, a=1); self.adv(0, 100, a=1); self.tk(1)
        self.assertEqual((self.m.g(self.m.ledger(1), 8, 8), self.m.g(2, 8, 8, True)), (100, -100))
    def test_30_param_bounds(self):
        for k in (dict(R=5), dict(TIMER=NEVER), dict(MAX=100_000_000), dict(DCOUNT=256)):
            self.assertRaises(Refused, Model, **k)
        Model(MAX=9, DSUM=1, DCOUNT=0)
    def test_31_timer_zero(self):
        self.m = Model(TIMER=0); self.open(0, 50000)
        self.dec(0, 1, 0); self.dec(1, 1, 1); self.assertEqual((self.code(0), self.code(1)), (1, 5))
    def test_32_egress_bytes(self):
        self.dec(0, 100, NEVER); e = self.m.egress[0]
        self.assertEqual((e[22], struct.unpack_from("<I", e, 80)[0], struct.unpack_from("<I", e, 40)[0]), (2, NEVER, crc(e)))
    def test_33_stmt_example(self):
        self.m = Model(); self.open(0, 50000); self.tk(0)
        self.dec(1, 30000, 0); self.rcd(1, 30000); self.clr(1, 30000); self.tk(24)
        z = self.m.stmt(0, 0); self.assertEqual(z, 5)
        self.assertEqual([self.m.g(z, 16, 8), self.m.g(z, 32, 4), self.m.g(z, 44, 4)], [30000, 21207, 2500])


unittest.main()
