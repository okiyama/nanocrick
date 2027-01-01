import sys
p=sys.argv[1]+'/gym/card-year/src/proof/check.rs'; s=open(p).read()
def sub(a,b):
    global s; assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
sub('NC-GYM-CARD-PROOF-596, NC-GYM-CARD-PROOF-1063\npub(crate) fn cases','NC-GYM-CARD-PROOF-596, NC-GYM-CARD-PROOF-1063, NC-GYM-CARD-PROOF-1203\npub(crate) fn cases')
sub('"fees", "hostile-fees"].map(whole));','"fees", "hostile-fees", "expiry", "hostile-expiry"].map(whole));')
sub('''        cases.extend(of_version_2.map(|kind| whole(&format!("hostile-payments-{kind}"))));
''','''        cases.extend(of_version_2.map(|kind| whole(&format!("hostile-payments-{kind}"))));
        cases.push(whole("hostile-expiry-clearing_after_expiry"));
''')
sub('''        let version_3 = |n: u8| (constants.rules_version() >= 3).then_some(n);
        for n in (1..=13).chain([17]).chain([19, 20, 22].into_iter().filter_map(version_2)).chain([24, 25].into_iter().filter_map(version_3)) {
''','''        let version_3 = |n: u8| (constants.rules_version() >= 3).then_some(n);
        let version_4 = |n: u8| (constants.rules_version() >= 4).then_some(n);
        let of_one_image = [19, 20, 22].into_iter().filter_map(version_2).chain([24, 25].into_iter().filter_map(version_3)).chain((26..=28).filter_map(version_4));
        for n in (1..=13).chain([17]).chain(of_one_image) {
''')
sub('''        for n in [18].into_iter().chain(version_2(23)) {
''','''        for n in [18].into_iter().chain(version_2(23)).chain([29, 30].into_iter().filter_map(version_4)) {
''')
open(p,'w').write(s)
