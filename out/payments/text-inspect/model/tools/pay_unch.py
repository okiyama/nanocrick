exec(open('lines.py').read().split("print('base'")[0])
kw=re.compile(r'payment|PAYMENT|open_to_buy|minimum_due|slot_count|past_due|late_fee|cycle_late|posted_balance|V14|V20|V2[1245]|every byte|no other|LEDGER',)
skip=re.compile(r'lower than 15|below 15|`R` (?:is|=) [1-5]\b(?! or higher)')
n=0
for k in a:
    if k in b and a[k]==b[k] and kw.search(b[k][1]) and not skip.search(b[k][1]) and not k.startswith('NC-GYM-CARD-RULES-INTEREST') and ('RULES' in k or 'ENGINE' in k):
        n+=1; print(f"{k[12:]} [{b[k][0]}] {b[k][1][:420]}")
print(n)
