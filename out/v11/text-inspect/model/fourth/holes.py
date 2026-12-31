"""The two holes the author names, from the records alone: run in a directory whose cards are the text to be tried."""
import story as st
C = 'claim {}: purchase 0, {}, {}, posted 1 Jan, statement 0'; A, U = 'not as agreed', 'unauthorized'
def go(name, rows, days=50, **k): m = st.run(7300, days, rows, **k); l = m.ledger(0); print(name, l.posted_balance, l.interest_sum, [(m.dispute(0, i).fee_credited, m.dispute(0, i).interest_credited) for i in range(3)])
B = [('1 Jan', 'purchase 0 of 160000'), ('1 Jan', 'purchase 1 of 50000')]
def late(stamp): return B + [('5 Jan', C.format(0, 60000, A)), ('3 Feb', 'verdict 0: withdrawn 60000' + stamp), ('10 Feb', C.format(1, 160000, A)), ('15 Feb', 'verdict 1: upheld 160000')]
if __name__ == '__main__':
    go('late withdrawal, stamped 6 Jan', late(', stamped 6 Jan 12:00')); go('the same, not stamped', late('')); go('never bought', [('1 Jan', 'purchase 1 of 50000')])
