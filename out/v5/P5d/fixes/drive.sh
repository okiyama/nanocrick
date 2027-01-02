#!/bin/bash
# drive.sh: the plants of finding 1 to 5 in packs, one pack waiting or running at a time.
F=~/projects/nanocrick-notes/out/v5/P5d/fixes; S=~/projects/slot.sh
: > $F/plants-summary.txt
p() { $S timeout 595 $F/pack.sh plant "$@"; }
p none=a_life_of_the_version+a_raw_life+a_life_writes+a_record_that_is_changed+a_run_over_a_directory+the_suite_passes LATE-STAGES=a_life_of_the_version LATE-STAGES,COUNT-AT-ONCE=a_life_of_the_version RULES-FROM-REQUEST=a_life_writes_down_what REACHED-ONE-MORE=a_life_writes_down_its_phase RAW-RECORD-TOUCHES=a_raw_life NEVER-LOOKS-AGAIN=a_record_that_is_changed ALWAYS-FRESH=a_run_over_a_directory ORACLE-IS-T0=the_throughout_run_is_held_to REPORT-SWAPS-SINKS=the_suite_passes REPORT-NO-RULES=the_suite_passes
p NO-TABLES-NEEDED=a_table_that_is_not_there MISSING-TABLE-IS-EQUAL=a_table_that_is_not_there NO-LINE-NUMBERS=a_run_that_was_not_made KILL-026-ANYWHERE=a_run_that_was_not_made T3-ONCE=a_run_that_was_not_made INVARIANTS-T1-ONLY=a_changed_run_whose
p LIMIT-DEAD-ALWAYS=who_ran STOP-NOT-OFFERED=who_ran ARGS-LOOSE=who_ran T0-ONE-LIFE-ONLY=the_throughout_run_is_judged LONG-NEEDS-NO-FIRST=a_year_with JULY-NOT-NEEDED=a_year_with
p T0-RESTARTED=the_complete_comparison AFTER-KILL-EARLY=the_complete_comparison
echo done >> $F/plants-summary.txt
