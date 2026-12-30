import re
from coll import *
pat=re.compile(r'(?<![\d.§])6(?![\d,.]\d)|5 and 7|5 or 7|version 5|`R`? = 5|5 or lower|is 5\b|kind 7|response = APPROVED|`response` 1|APPROVED|no flag|every flag|flags? 0|`R = 5|bit 2|no (rules )?version|1 to 5')
print('=== lines')
for i in sorted(v):
    if i in b and v[i][1]==b[i][1]: continue
    if pat.search(v[i][1]): print(('NEW ' if i not in b else 'CHG '),i.replace('NC-GYM-CARD-',''),v[i][1][:330])
