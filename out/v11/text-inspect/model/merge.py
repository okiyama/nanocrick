"""Hard place 4: RD1 to RD6 of disputes-refunds-examples.md worked with version 9's due test (refunds-design.md 7.3, 7.4 at c9e66137) and version 11's
statement test, once side by side as the two texts stand and once joined by T1 to T3. One purchase of 100,000 and one of 50,000 on S0 (all old)."""
M = lambda b, x=0: 0 if b <= 0 else min(b, 99999999, max(2500, b // 100 + x))
def work(name, new, posted, claimed, refund, verdict=None, order='claim first'):
    # what S0 asks for in full
    v9_rest = max(0, claimed - refund)                                 # refunds-design 11: only the rest of the disputed amount comes off
    t2 = min(claimed, max(0, posted - refund))                         # T2: so much as was posted and not refunded
    both = new - claimed - refund
    print(f'{name}: asks for: both off {both} (minimum {M(both)}); refund first, version 9 words {new - refund - v9_rest}; T2 {new - refund - t2} (minimum {M(new - refund - t2)})', end='')
    if verdict is not None: print(f'; credit as DISP-061 stands {min(verdict, claimed)}, balance {new - refund - min(verdict, claimed)}; with T3 {min(verdict, claimed, max(0, posted - refund))}, balance {new - refund - min(verdict, claimed, max(0, posted - refund))}', end='')
    print()
work('RD1', 150000, 100000, 100000, 100000, 100000); work('RD2', 150000, 100000, 100000, 40000, 100000); work('RD3', 150000, 100000, 30000, 40000, 30000)
print('RD5: credit 100,000 then refund 100,000: balance', 150000 - 100000 - 100000, '; refunds 9 and credits 11 for one posting of 100,000:', 200000)
