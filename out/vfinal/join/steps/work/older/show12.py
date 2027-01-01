import re,sys
pat=re.compile(r"(?:(?:\d, )*\b\d,? (?:or|and) 10\b(?! ?(?:or|and) 12)|neither \d nor 10\b|(?:versions?|from|`rules_version`|is) \d+ to 10\b(?! (?:or|and) 12)|\b\d to 10\b)")
for f in sys.argv[1:]:
    for n,l in enumerate(open(f,encoding='utf-8'),1):
        for m in pat.finditer(l):
            i=re.match(r'- \[.\] \*\*NC-GYM-CARD-(\S+?)\*\*',l)
            print(f.split('/')[1][:13],n,i[1] if i else '','|',l[max(0,m.start()-70):m.end()+45].replace('\n',' '))
