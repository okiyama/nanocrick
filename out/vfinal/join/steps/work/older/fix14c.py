import sys; sys.path.insert(0,'..')
from ed import *
sub('PAYOUT-078',"and in one that is received and not credited, bit 3 of byte 49 as well (VR1)","in one that is received and not credited, bit 3 of byte 49 as well; and the `refunded` of an ended dispute free to be above 0 when a refund that was taken back names its approval (VR1)")
F='rules/credit-balance-design.md'
s=T[D+F]; i=s.index("7. What becomes of a claim that was refused"); j=s.index("8. Which comes first on a day")
T[D+F]=s[:i]+"""7. What becomes of a dispute that was decided while its purchase stood refunded, when the refund is taken back. Nothing judges it again:

   | A purchase of 60,000, refunded on 10 January | As the lines have it | The other value |
   |---|---|---|
   | claimed on 5 January; found for the cardholder on the 11th, in the window before the take-back | the dispute credits 0, since the refund had returned the money; after the take-back the cardholder has won and owes 60,000, on which no interest is charged | 0 owed: the dispute credits what the take-back put on again, or the take-back is refused |
   | claimed on the 11th, in the window before the take-back | refused, nothing is left (state 11); 60,000 owed and not in dispute | 60,000 in dispute: the claim is judged again |

"""+s[j:]
save()
