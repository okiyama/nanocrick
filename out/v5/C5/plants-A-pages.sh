#!/bin/bash
# plants-A-pages.sh CLONE : the plants of Part A that change a page and need no build. Run in one shared slot:
#   ~/projects/slot.sh timeout 590 bash plants-A-pages.sh CLONE > CLONE/../logs/plants-pages.log 2>&1
# Each plant changes README.md or BREAKS.md of the clone, runs the one test that should notice, and puts the page back.
export PATH="$HOME/.cargo/bin:$PATH"; export CARGO_BUILD_JOBS=4
cd "$1/gym/card-year" || exit 2
echo "head $(git rev-parse HEAD) changed $(git status --porcelain --untracked-files=no | wc -l)"; echo "clock $(tail -1 ~/projects/clock.log)"
EXPIRY=1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f
LIMITS=a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142
LATE=4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4
README_TEST="--test proof-matrix -- --exact readme::every_command_of_the_readme_given_in_its_order_prints_the_lines_shown_below_it"
PINS_TEST="--test proof-matrix -- --exact a_run_of_slice_of_payments_of_fees_of_expiry_and_of_limits_prints_the_digests_the_readme_shows"
COUNT_TEST="--test proof-evidence -- --exact mutants::the_readme_and_the_section_on_surviving_mutants_give_the_number_of_mutants_of_the_list"
one() { local name="$1" edit="$2" test="$3"
  echo "=== $name"; python3 -c "$edit" || { echo "PLANT NOT APPLIED"; git checkout -q README.md BREAKS.md; return; }
  git diff --stat -- README.md BREAKS.md | tail -1
  # shellcheck disable=SC2086
  cargo test -p nc-gym-card $test 2>&1 | grep -E '^test |^test result|README.md line|README.md|BREAKS.md|left:|right:' | cut -c1-400
  git checkout -q README.md BREAKS.md; }
SUB='import sys,re
def sub(path,old,new,count=None):
    s=open(path).read(); n=s.count(old); assert n>=1 and (count is None or n==count),(path,old,n); open(path,"w").write(s.replace(old,new))
'
one "none (README test)" "pass" "$README_TEST"
one "none (count test)" "pass" "$COUNT_TEST"
one "P08 the digests of expiry and limits exchanged in the README (m3 p08)" "$SUB
s=open('README.md').read(); assert s.count('$EXPIRY')==1 and s.count('$LIMITS')==2
open('README.md','w').write(s.replace('$EXPIRY','@').replace('$LIMITS','$EXPIRY').replace('@','$LIMITS'))" "$README_TEST"
one "P08 again: the test of the five pins alone does not notice" "$SUB
s=open('README.md').read()
open('README.md','w').write(s.replace('$EXPIRY','@').replace('$LIMITS','$EXPIRY').replace('@','$LIMITS'))" "$PINS_TEST"
one "P09 the digest of the late fixture altered in the README (m3 p09)" "$SUB
sub('README.md','$LATE','${LATE%4}5',1)" "$README_TEST"
one "COUNT-README the README says 114 mutants" "$SUB
sub('README.md','The list of \`mutants\` holds 153 defects','The list of \`mutants\` holds 114 defects',1)" "$COUNT_TEST"
one "COUNT-BREAKS Surviving mutants ends at 114" "$SUB
sub('BREAKS.md','The list has held 153 since','The list held 153 since',1)" "$COUNT_TEST"
echo "clock $(tail -1 ~/projects/clock.log)"
