import sys; sys.path.insert(0,'..')
from ed import *
sub('PAY-055',"and `missing(m − 1)` is greater than 0 or, for a disputed account, the","and, for an account that is not disputed, `missing(m − 1)` is greater than 0 or, for a disputed one, the")
sub('PAY-056',"and `missing(m − 1)` is 0 or less or, for a disputed account, the","and, for an account that is not disputed, `missing(m − 1)` is 0 or less or, for a disputed one, the")
sub('PAY-136',"add to `LEDGER.interest_sum` (`i64` at byte 40) `missing(m − 1) × (d + 1 − cut_day)`","add to `LEDGER.interest_sum` (`i64` at byte 40), for an account that is not disputed, `missing(m − 1) × (d + 1 − cut_day)`")
sub('PAY-136',"or, for a disputed account, what","or, for a disputed one, what")
save()
