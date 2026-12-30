from lines import *
b,_=lines(B)
import re
# lines of engine/world/proof about version 7 "is 7" with no 8 counterpart, unbounded lines naming bytes that version 8 uses
for k,(f,m,t) in b.items():
    if 'INTEREST' in k: continue
    if re.search(r'56\s*(?:to|\.\.)\s*6[34]|40\s*(?:to|\.\.)\s*4[78]|\b41\s*(?:to|\.\.)\s*6[34]|65 to 127|bytes? 57|6 to 7|6\.\.8|28\.\.64|46\.\.64|1\.\.64',t): print(m,k[12:],t[:420]); print()
