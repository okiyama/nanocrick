import re,sys
R=sys.argv[1]+'/gym/card-year/src/proof/'
p=R+'cli.rs'; s=open(p).read(); a='never cleared, which need version 4:\n'; assert s.count(a)==1
open(p,'w').write(s.replace(a,'never cleared, which need version 4 or\nhigher:\n'))
p=R+'compare/payments/expiries.rs'; s=open(p).read()
s=s.replace('    /// `C`, the statement slots of an account.\n    pub cycles: u32,\n',''); s,n=re.subn(r'^ +cycles: \d+,\n','',s,flags=re.M); assert n==5 and 'cycles' not in s,n
open(p,'w').write(s)
