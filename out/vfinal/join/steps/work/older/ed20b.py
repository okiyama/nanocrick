exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/docs20.py').read().split("d='docs/")[0])
e('entry-limits/entry_docs.py',
 ("r'the lines of version 12, and (\\w+) more\\. The five run parameters stand directly after `(\\w+)`, the five","r'the lines of version 17, and (\\w+) more, so that[^\\n]*? The five run parameters stand directly after `(\\w+)`[^\\n]*?, the five"),
 ("r'each of the (\\w+) that version 12 does not have'","r'each of the (\\w+) that version 17 does not have, applied three'"),
 ("r'gives \\((\\d+) to (\\d+)\\) into', 1, names['ENTRY'])","r'gives \\((\\d+) to 7 or 9 to (\\d+)\\) into', 1, names['ENTRY'])"),
 ("r'for (\\d) to (\\d+) and (\\d+), or as (\\d+) `DECLINED_(\\w+)`', 0, names['CONTROL'], 15, names['ENTRY'], 'ENTRY')","r'for 0 to 7, 9, (\\d+), 12 and 15, or as (\\d+) `DECLINED_(\\w+)`', names['CONTROL'], names['ENTRY'], 'ENTRY')"),
 ("\\(1 (\\w+), 2 (\\w+), 3 (\\w+)\\), plus (\\d+)","\\(1 (\\w+), 2 (\\w+)\\), plus (\\d+)"),
 ("0, 8, 32, 'proven', 'claimed', 'refused', A.MARK","0, 8, 32, 'proven', 'claimed', A.MARK"),
 ("the (\\w+) rule or the (\\w+) rule to a marked","the (\\w+) rule, the release rule or the (\\w+) rule to a marked"),
 ("r'of (\\d) to (\\d) or (\\d) to (\\d+) \\((\\d+) to (\\d+), which', 2, 5, 7, 15, names['ENTRY'] + 1, 14)","r'of (\\d) to (\\d), 7 to (\\d+) or 13 to 15 \\(8, 13 and 14, which', 2, 5, names['ENTRY'])"),
 ("r'bytes 42 to 43 of AUTH slots, bytes (\\d+) to (\\d+), (\\d+) and (\\d+) of AUTH slots', 32, 35, 38, 39)","r'and bytes (\\d+) and (\\d+) to (\\d+) of AUTH slots', 39, 56, 59)"),
 ("r'shall be (\\d+) to (\\d+) and (\\d+) to (\\d+) \\(V13\\)', 6, 7, 46, 47)","r'zero but for byte (\\d+) of every AUTH slot, so that (\\d+) to (\\d+) are the reserved', 39, 46, 47)"),
 ("whose `op_scratch\\[0\\]` is (not \\d) and whose request number is `network_next \\+ (\\d+)` or more', 'DROP', 'not %d' % A.PROVEN, A.WINDOW)","whose `op_scratch\\[0\\]` is (\\d) and whose request number is `network_next \\+ (\\d+)` or more', 'DROP', A.CLAIMED, A.WINDOW)"),
 ("r'whose `op_scratch\\[0\\]` is (not \\d) and whose request number is `network_next \\+ (\\d+)` or more', ('not %d' % A.PROVEN, str(A.WINDOW))","r'whose `op_scratch\\[0\\]` is (\\d) and whose request number is `network_next \\+ (\\d+)` or more', (str(A.CLAIMED), str(A.WINDOW))"))
