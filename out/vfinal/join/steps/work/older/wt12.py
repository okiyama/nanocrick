import re
bad=0
def sub(f,*p):
    global bad
    s=open(f,encoding='utf-8').read()
    for a,b in p:
        c=s.count(a)
        if c!=1: bad+=1; print('!!',f,c,a[:150])
        else: s=s.replace(a,b)
    open(f,'w',encoding='utf-8').write(s)
T='gym/card-year/third-model/tokens/'
sub('docs/intent/gym/card-year/world/world-design.md',("It has 3,882 records with 1,484 requests, 1,004 of them with a number; 47 numbers are issued and 14 ended by a record.","It has 3,875 records with 1,480 requests, 993 of them with a number; 46 numbers are issued and 7 ended by a record."))
sub(T+'tokens_world.py',("            ('records_advice', ['records_credential","            ('records_refund', ['records_credential"),
("is given one that puts the CREDENTIAL records and the numbers into the stream before it plays a record.\"\"\"","is given one that puts the CREDENTIAL records and the numbers into the stream before it plays a record. Nothing of versions 7 to 9 is\nin it: `credentialed` has the settings of `presented`, with which nothing of them happens.\"\"\""))
sub(T+'tokens_docs.py',
("('ENGINE-OPS-011', 'ENGINE-OPS-107')),  # 107 is a number that version 10 does not use","('ENGINE-OPS-011',)),"),
("ENDS = r'`R` is (6 to 11|10 or 11|11 or lower)'\nBELOW = r'`R` is (6 to 9|6 to 11|10 or 11|11 or lower)'","ENDS = r'`R` is (6 to 11|8 to 11|9 to 11|9, 10 or 11|10 or 11|11 or lower)'\nBELOW = r'`R` is (9 to 11|9$|10$|6 to 9|6 to 11|8 to 11|9, 10 or 11|10 or 11|11 or lower)'"),
("r'(?s)### 16\\.6.*?RULES_VERSIONS: \\[u32; (\\d)\\] = \\[1, 2, 3, 4, 5, 6, 10, (\\d+)\\]', 8, 12)","r'RULES_VERSIONS: \\[u32; (\\d+)\\] = \\[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, (\\d+)\\]', 11, 12)"),
("r'one of version 12 (\\w+) more than that'","r'a version 12 manifest (\\w+) more \\(§20\\.4\\)'"),
("r'and (\\d+) and (\\d+) those of version 12'","r'and (\\d+) and (\\d+), of version 12 worlds only'"),
("min(w.KINDS) - 1, WORDS[len(w.KINDS)])\n    says(W_, r'MUTATION_KINDS: \\[&str; (\\d+)\\]', max(w.KINDS))","BELOW_12, WORDS[len(w.KINDS)])\n    says(W_, r'MUTATION_KINDS: \\[&str; (\\d+)\\]', BELOW_12 + len(w.KINDS))\n    says(W_, r'The numbers (\\d+) to (\\d+) name no kind', BELOW_12 + 1, min(w.KINDS) - 1)"),
("FIELDS = {48:","BELOW_12 = max(w.fw.KINDS)                                  # the mutation kinds of version 10\nFIELDS = {48:"),
)
print(bad)
