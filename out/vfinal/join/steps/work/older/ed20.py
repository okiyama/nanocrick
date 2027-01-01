exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/docs20.py').read().split("d='docs/")[0])
e('entry-limits/entry_docs.py',
 ("ENDS = r'`R` is (6|10|12) to 19|`R` is 19 or lower|manifest is 12 to 19'","ENDS = r'`R` is (6|10|12|17) to 19|`R` is 19 or lower|manifest is 1[27] to 19'"),
 ("    ended = {'PROOF-1847'}                                  # named in the prose of its part\n    err += [('counterpart of PROOF-1847', '')] * ('`NC-GYM-CARD-PROOF-1847` ends at version 19, and its counterpart is `NC-GYM-CARD-PROOF-2427`' not in docs[PS])\n","    ended = set()\n"),
 ("for _ in range(10)), *want, code())","for _ in range(9)), *want, code())"),
 ("order = ['route', 'token', 'card number', 'not open', 'presentation', 'request limit',","order = ['route', 'token', 'card number', 'not open', 'request limit',"),
 ("RULES_VERSIONS: \\[u32; (\\d+)\\] = \\[1, 2, 3, 4, 5, 6, 10, 12, (\\d+)\\]', 9, 20)","RULES_VERSIONS: \\[u32; (\\d+)\\] = \\[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, (\\d+)\\]', 13, 20)"),
 ("    says(W_, r'Version 20 has the (\\d+) kinds of version 12 and (\\w+) more', min(w.KINDS) - 1, WORDS[len(w.KINDS)])\n    says(W_, r'MUTATION_KINDS: \\[&str; (\\d+)\\]', max(w.KINDS))\n","    rows = len(re.findall(r'^\\| \\d+ \\| `\\w+` \\|', documents()[W_], re.M))\n    says(W_, r'MUTATION_KINDS: \\[&str; (\\d+)\\]', rows)\n    says(W_, r'the first (\\d+) for 17, (all) for 20', rows - len(w.KINDS), 'all')\n"),
 ("r'\\| 87 \\|[^\\n]*?\\| (\\d+) copies","r'\\| 190 \\|[^\\n]*?\\| (\\d+) copies"),
 (", 'account is not open', 'presentation is refused', 'request limit",", 'account is not open', 'request limit"),
 ("'proven', 'claimed', 'refused', A.MARK,","'proven', 'claimed', A.MARK,") if False else ("\\(1 (\\w+), 2 (\\w+), 3 (\\w+)\\), plus (\\d+)","\\(1 (\\w+), 2 (\\w+)(?:, 3 (\\w+))?\\), plus (\\d+)") if False else ("mutants in proof-design.md section 30.6","mutants in proof-design.md section 30.6"))
