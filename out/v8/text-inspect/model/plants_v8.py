"""Errors planted by the inspector, none of them in the author's list of 55, run through the author's own `misreadings` command.
python3 plants_v8.py DIR [N]   DIR: the author's gym/card-year/third-model/interest"""
import sys
sys.path.insert(0, sys.argv[1])
import interest_check as c
B, OWED, DAYS, FRESH, BACK, FAIL, MARK, DIVIDE, COSTS, LEAST, NEXT, DROP, FLAG, RATE, END, method = (
    c, c.OWED, c.DAYS, c.FRESH, c.BACK, c.FAIL, c.MARK, c.DIVIDE, c.COSTS, c.LEAST, c.NEXT, c.DROP, c.FLAG, c.RATE, c.END, c.method)
CLOSE = "        self.run_to(a, d)\n        marks, rate"
c.W[:] = [
    ("P1 the closing day counts to the next cycle", (CLOSE, CLOSE.replace("(a, d)", "(a, d - 1)"))),
    ("P2 after a close the purchases of the step count on every day", (NEXT, NEXT + "        self.fresh[led] = 0\n")),
    ("P3 what was fresh is kept for the next step", ("self.S, self.fresh, self.since = S, {}, dict", "self.S, self.since = S, dict")),
    ("P4 payments of a step count from the day after its closed days", method(
        "    def credit_after(self):\n        pass\n"), (OWED, OWED + "        owed += self.late_pay.get(led, 0) if self.g(led, 57, 1) else 0\n"),
        ("        self.S, self.fresh, self.since = S,", "        self.late_pay = {self.ledger(a): self.g(self.ledger(a), 32, 6) % 2**43 for a in range(self.p.a)}\n        self.S, self.fresh, self.since = S,")),
    ("P5 the unpaid part counts from the day after the closing day, also when the cut was late", (BACK, BACK.replace("d + 1 - self.g(z, 28, 4)", "d - self.g(z, 24, 4)"))),
    ("P6 a statement that was never tested counts as failed at the close", (CLOSE, CLOSE.replace("        marks, rate",
        "        zz = self.stmt(a, c - 1) if c else 0\n        if c and self.g(zz, 32, 4) >= d and self.g(zz, 16, 8, True) > self.g(led, 48, 8, True):\n            self.s(led, 57, 1, self.g(led, 57, 1) | 2)\n        marks, rate"))),
    ("P7 the minimum takes its hundredth of the balance without interest", (LEAST, "max(least, i + self.g(z, 42, 2) + (b - i) // 100)")),
    ("P8 the minimum leaves the late fee out where there is interest", (LEAST, "max(least, i + self.g(z, 42, 2) * (i == 0) + b // 100)")),
    ("P9 NO_GRACE takes the place of PAST_DUE", (FLAG, "        self.s(z, 41, 1, 2 if marks & 2 else self.g(z, 41, 1))\n")),
    ("P10 the product of sum and rate is formed in 64 bits", (DIVIDE, "        i = q * rate % 2**64 // YEAR\n")),
    ("P11 the rate is cut to a whole percent", (DIVIDE, "        i = q * (rate // 100 * 100) // YEAR\n")),
    ("P12 a rejected opening leaves its rate", ("            self.dlq[k] = bytes(rec[:45])", "            self.s(h, 6, 2, rate) if 1 <= h <= self.p.a else None\n            self.dlq[k] = bytes(rec[:45])")),
    ("P13 the interest reaches open-to-buy a step later", (COSTS, COSTS + "        self.add(au, 8, 8, i)\n"),),
    ("P14 the full-balance test compares with the minimum when the cycle began charged", (FAIL, "        if (unpaid > 0 if self.g(led, 57, 1) % 2 == 0 else self.g(z, 44, 4) > self.g(led, 48, 8, True)):\n")),
    ("P15 the sum on a statement of a free cycle is shown", ("        self.s(z, 56, 8, q)\n", "        self.s(z, 56, 8, self.g(led, 40, 8, True))\n")),
    ("P16 the closing step reads the rate as signed 14 bits", ("rate = self.g(led, 57, 1), self.g(au, 6, 2)", "rate = self.g(led, 57, 1), self.g(au, 6, 2) % 8192")),
    ("P17 grace is judged against purchases and payments, not the statement", (BACK, BACK), (FAIL, "        if unpaid - self.g(z, 42, 2) > 0:\n")),
    ("P18 unpaid interest does not cost grace", (FAIL, "        if unpaid - self.g(z, 56, 8, True) * self.g(self.auth(a), 6, 2) // YEAR > 0:\n")),
    ("P19 a statement in the last cycle of the range is charged to the end of the range", (DROP, "        self.s(led, 40, 8, 0) if c + 1 < self.C else None\n")),
    ("T1 text: a balance of 0 shows a date", ("            if rate and self.g(z, 16, 8, True) > 0:\n", "            if rate and self.g(z, 16, 8, True) >= 0:\n")),
    ("T2 text: the rate with one decimal", ("f'{rate / 100:.2f}%'", "f'{rate / 100:.1f}0%'")),
    ("T3 text: the words where interest was charged, not where NO_GRACE is set", ("self.g(z, 41, 1) & 2 else due", "q else due")),
    ("T4 text: the closing day in place of the due day", ("else due.isoformat()", "else closing.isoformat()")),
    ("T5 text: no interest shown on a statement without NO_GRACE", ("            i = q * rate // YEAR\n            if closing", "            i = q * rate // YEAR * (self.g(z, 41, 1) // 2)\n            if closing")),
    ("T6 text: the total of the year leaves out what is not yet on a statement with NO_GRACE", ("            total += i\n", "            total += i if self.g(z, 41, 1) & 2 else 0\n")),
    ("T7 text: the year of the due day decides", ("            if closing.year != year:\n                year, total = closing.year, 0\n", "            if due.year != year:\n                year, total = due.year, 0\n")),
    ("T8 text: past due hides the words", ("self.g(z, 41, 1) & 2 else due", "self.g(z, 41, 1) == 2 else due")),
]
sys.exit(not c.misreadings(int(sys.argv[2]) if len(sys.argv) > 2 else 48))
