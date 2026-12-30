S="gym/card-year/src/settle/settlement.rs"; N="gym/card-year/src/ops/network.rs"; R="gym/card-year/src/proof/report_cmd.rs"
C="gym/card-year/src/proof/run_cmd.rs"; V="gym/card-year/src/proof/run_cmd/vouch.rs"
def t(case):
    if case=="F0-aimed": return "proof-kill a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle"
    fam={"T":"overtaken","P":"payment"}.get(case[0],"fee")
    return f"proof-compare {fam}_case_{case.lower().replace('-','_')}_holds_of_the_program_a_user_runs"
LOOK="        let mut before = current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current;"
AMOUNT="        let amount = amounts.amount(before.any(|cycle| self.statement(account, cycle).late_fee() != 0));"
NOTE="        // The lesser of the two is at most the amount, so the cast keeps the value."
FEE="        let fee = u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16;"
SET="        ledger.set_cycle_late_fee(fee);"
POST="        ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));"
DAYS="""        for day in closed.start..closed.end {
            if self.has_payments() {
                self.test_due_day(day);
            }
            self.close_day(day);
        }"""
ANY="self.statement(account, cycle).late_fee() != 0"
MOVE="(u32::from(owed) << (n + 1) | ((1 << n) - 1))"
TAKE="""    if number >= ledger.payment_next() {
        if rules_version >= 3 {
            ledger.set_payments_owed(owed_after(ledger.payments_owed(), number - ledger.payment_next()));
        }
        ledger.set_payment_next(number.wrapping_add(1));
    } else if rules_version < 3 || !take_owed(&mut ledger, number) {
        return;
    }"""
YEAR="of_year.entry(civil(s.closing_day()).year)"
MOST="amounts.first.max(amounts.repeat)"
E=[
("The look back of the late fee covers five cycles.","M-FEE-FIVE-CYCLES","rules-6.6",S,"F2",None,"current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current","current.saturating_sub(u32::from(LATE_FEE_CYCLES) - 1)..current"),
("The look back of the late fee covers seven cycles.","M-FEE-SEVEN-CYCLES","rules-6.6",S,"F3",None,"current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current","current.saturating_sub(u32::from(LATE_FEE_CYCLES) + 1)..current"),
("The look back does not end at statement 0 and goes on in the statements of the account before.","M-FEE-ACCOUNT-BEFORE","rules-6.6",S,"F16",None,LOOK+"\n"+AMOUNT,"""        let all = i64::from(self.k.statements());
        let mut before = i64::from(current) - i64::from(LATE_FEE_CYCLES)..i64::from(current);
        let amount = amounts.amount(before.any(|cycle| match u32::try_from(cycle) {
            Ok(cycle) => self.statement(account, cycle).late_fee() != 0,
            Err(_) => account > 0 && all + cycle >= 0 && self.statement(account - 1, (all + cycle) as u32).late_fee() != 0,
        }));"""),
("A late fee may be higher than the minimum payment that was missed.","M-FEE-NO-CAP","rules-6.6",S,"F4",None,FEE,"        let fee = amount;"),
("A late fee is at most the part of the minimum payment that is still unpaid.","M-FEE-CAP-IS-UNPAID-PART","rules-6.6",S,"F6",None,"minimum_due()) as u16","minimum_due() - ledger.cycle_payments() as u32) as u16"),
("The two amounts are exchanged.","M-FEE-AMOUNTS-EXCHANGED","rules-6.6",S,"F0",None,"amounts.amount(before.any(","amounts.amount(!before.any("),
("A past-due mark makes a repeat, not a fee.","M-FEE-FROM-THE-MARKS","rules-6.6",S,"F14",None,ANY,"self.statement(account, cycle).flags() & statement_flags::PAST_DUE != 0"),
("Only a fee equal to the first amount makes a repeat.","M-FEE-ONLY-FIRST-COUNTS","rules-6.6",S,"F2",None,ANY,"self.statement(account, cycle).late_fee() == amounts.first"),
("A fee that was capped makes no repeat.","M-FEE-CAPPED-NOT-COUNTED","rules-6.6",S,"F15",None,ANY,"[amounts.first, amounts.repeat].contains(&self.statement(account, cycle).late_fee())"),
("The late fee is charged after the cycle closes of its step.","M-FEE-AFTER-CLOSE","rules-6.1",S,"F12",None,DAYS,"""        let mut postponed = Vec::new();
        for day in closed.start..closed.end {
            if self.has_payments() {
                let had: Vec<u16> = (0..self.k.accounts()).map(|account| self.ledger(account).cycle_late_fee()).collect();
                self.test_due_day(day);
                for account in (0..self.k.accounts()).filter(|_| self.k.late_fees().is_some()) {
                    let mut ledger = self.ledger(account);
                    let fee = ledger.cycle_late_fee();
                    if had[account as usize] == 0 && fee != 0 {
                        ledger.set_cycle_late_fee(0);
                        ledger.set_posted_balance(ledger.posted_balance().wrapping_sub(i64::from(fee)));
                        postponed.push((account, fee));
                    }
                }
            }
            self.close_day(day);
        }
        for (account, fee) in postponed {
            let mut ledger = self.ledger(account);
            ledger.set_cycle_late_fee(fee);
            ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));
        }"""),
("The late fee is counted among the purchases of the cycle as well.","M-FEE-IS-A-PURCHASE","rules-6.6",S,"F0",None,SET,SET+"\n        ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(fee)));"),
("A step that closes two cycles puts the late fee of the first on both statements: it is cleared once, at the end.","M-FEE-CLEARED-AFTER-THE-STEP","rules-6.4",S,"F17",None,DAYS,"""        let mut cut = Vec::new();
        for day in closed.start..closed.end {
            if self.has_payments() {
                self.test_due_day(day);
            }
            let had: Vec<(u16, u16)> = (0..self.k.accounts()).map(|a| (self.ledger(a).cycles_closed(), self.ledger(a).cycle_late_fee())).collect();
            self.close_day(day);
            for account in (0..self.k.accounts()).filter(|_| self.k.late_fees().is_some()) {
                let ((closed, fee), mut ledger) = (had[account as usize], self.ledger(account));
                if ledger.cycles_closed() != closed {
                    ledger.set_cycle_late_fee(fee);
                    cut.push(account);
                }
            }
        }
        for account in cut {
            self.ledger(account).set_cycle_late_fee(0);
        }"""),
("All due tests of a step are made before its first cycle close.","M-FEE-DUE-TESTS-FIRST","rules-6.1",S,"F18",None,DAYS,"""        for day in closed.start..closed.end {
            if self.has_payments() {
                self.test_due_day(day);
            }
        }
        for day in closed.start..closed.end {
            self.close_day(day);
        }"""),
("The late fee is left out of the minimum payment.","M-FEE-NOT-IN-MINIMUM","rules-6.5",S,"F0",None,"(balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee))","(balance / MINIMUM_PAYMENT_DIVISOR)"),
("A run of rules version 2 charges late fees.","M-FEE-AT-VERSION-2","rules-6.6",S,"P0",None,"                if let Some(amounts) = self.k.late_fees() {","                {\n                    let amounts = self.k.late_fees().unwrap_or(LateFees { first: 3_000, repeat: 4_100 });"),
("The settlement decides between the two amounts from what it remembers of its own charges. Only a restart shows it.","M-FEE-MEMORY","rules-6.6",S,"F0-aimed",t("F0"),"\n".join([LOOK,AMOUNT,NOTE,FEE,SET]),"""        static CHARGED: std::sync::Mutex<Vec<(u32, u32)>> = std::sync::Mutex::new(Vec::new());
        let mut charged = CHARGED.lock().unwrap();
        let before = current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current;
        let amount = amounts.amount(charged.iter().any(|(of, cycle)| *of == account && before.contains(cycle)));
"""+FEE+"""
        if fee > 0 {
            charged.push((account, current));
        }
"""+SET),
("The report counts a late fee in the year in which its statement is due.","M-FEE-YEAR-OF-DUE-DAY","report-late-fee",R,"F19",None,YEAR,"of_year.entry(civil(s.due_day()).year)"),
("The report adds up the late fees of all years.","M-FEE-ALL-YEARS","report-late-fee",R,"F11",None,YEAR,"of_year.entry(0)"),
("The report adds up the late fees of all accounts.","M-FEE-ALL-ACCOUNTS","report-late-fee",R,"F16",None,"                *this_year += u64::from(s.late_fee());","""                for other in 0..constants.accounts() {
                    *this_year += u64::from(StatementSlot(image.slot(constants.statement(other, cycle))).late_fee());
                }"""),
("The cap of the late fee is the low 16 bits of the minimum payment.","M-FEE-CAP-16-BITS","rules-6.6",S,"wide-minimum",None,"minimum_due()) as u16","minimum_due() as u16 as u32) as u16"),
("An amount of the late fee is read as a number with a sign.","M-FEE-SIGNED","rules-6.6",S,"wide-amount",None,"\n".join([FEE,SET,POST]),"""        let fee = i64::from(amount as i16).min(i64::from(self.statement(account, current - 1).minimum_due()));
        ledger.set_cycle_late_fee(fee as u16);
        ledger.set_posted_balance(ledger.posted_balance().wrapping_add(fee));"""),
("The step credits all 48 bits of the window, so an owed number becomes money.","M-OWED-IS-MONEY","rules-6.5",S,"T7",None,"ledger.payments_window(self.k.rules_version()) as i64","ledger.payments_window(2) as i64"),
("The step clears the owed numbers with the window.","M-OWED-CLEARED-BY-STEP","rules-6.5",S,"T7",None,"        ledger.set_payments_window(0, self.k.rules_version());","        ledger.set_payments_window(0, 2);"),
("Four numbers below the highest can still be taken.","M-OWED-REACH-OF-FOUR","rules-5.6",N,"T2",None,"below > OWED_NUMBERS + 1 {","below > OWED_NUMBERS {"),
("The number just out of reach is taken as well.","M-OWED-SIXTH-TAKEN","rules-5.6",N,"T2",None,"    if below < 2 || below > OWED_NUMBERS + 1 {\n        return false;","    if below < 2 || below > OWED_NUMBERS + 1 {\n        return below == OWED_NUMBERS + 2;"),
("A number taken out of turn stays owed, so a repeat is credited again.","M-OWED-BIT-KEPT","rules-5.6",N,"T10",None,"    ledger.set_payments_owed(owed & !bit);\n    true","    true"),
("A number taken out of turn becomes the next one.","M-OWED-LOWERS-NEXT","rules-5.6",N,"T1",None,"    ledger.set_payments_owed(owed & !bit);","    ledger.set_payments_owed(owed & !bit);\n    ledger.set_payment_next(number);"),
("The owed numbers stay in their places when the highest number rises.","M-OWED-DO-NOT-MOVE","rules-5.6",N,"T4",None,MOVE,"(u32::from(owed) | ((1 << n) - 1))"),
("A payment in turn forgets the numbers owed before it.","M-OWED-FORGOTTEN","rules-5.6",N,"T5",None,MOVE,"((1 << n) - 1)"),
("The numbers just passed over are not owed.","M-OWED-NOT-MARKED","rules-5.6",N,"T1",None,MOVE,"(u32::from(owed) << (n + 1))"),
("The number that was the highest is owed although it has come.","M-OWED-HIGHEST-MARKED","rules-5.6",N,"T5",None,MOVE,"(u32::from(owed) << (n + 1) | ((1 << (n + 1)) - 1))"),
("The operator writes the owed numbers to the slot and decides from a copy in its own memory. Only a restart shows it.","M-OWED-MEMORY","card.network",N,"T8","proof-compare the_overtaken_case_t8_without_a_stop_holds_of_the_program_a_user_runs",TAKE,"""    static OWED: std::sync::Mutex<Vec<(u32, u8)>> = std::sync::Mutex::new(Vec::new());
    let (mut copies, of_version_3, written) = (OWED.lock().unwrap(), rules_version >= 3, ledger.payments_owed());
    let at = copies.iter().position(|(slot, _)| *slot == rec.domain_id).unwrap_or(copies.len());
    if at == copies.len() {
        copies.push((rec.domain_id, 0));
    }
    if of_version_3 {
        ledger.set_payments_owed(copies[at].1);
    }
    if number >= ledger.payment_next() {
        if of_version_3 {
            ledger.set_payments_owed(owed_after(ledger.payments_owed(), number - ledger.payment_next()));
        }
        ledger.set_payment_next(number.wrapping_add(1));
    } else if !of_version_3 || !take_owed(&mut ledger, number) {
        if of_version_3 {
            ledger.set_payments_owed(written);
        }
        return;
    }
    if of_version_3 {
        copies[at].1 = ledger.payments_owed();
    }"""),
("A run of rules version 2 takes a payment out of turn.","M-OWED-AT-VERSION-2","rules-5.6",N,"P11",None,"rules_version < 3 || !take_owed(&mut ledger, number)","rules_version >= 3 && !take_owed(&mut ledger, number)"),
("The report names the first amount as the most a late payment can cost.","M-OWED-REPORT-FIRST","report-late-fee",R,"F0",None,MOST,"amounts.first"),
("The report names the repeat amount as the most a late payment can cost.","M-OWED-REPORT-REPEAT","report-late-fee",R,"F22",None,MOST,"amounts.repeat"),
("A stream is generated before the memory and the threads of the run are known to be there.","M-RUN-LIMITS","run-memory-and-threads",C,"@limits a_run_whose_memory_or_threads_cannot_be_had_is_refused_before_a_stream_is_generated",None,"        super::cli::check_before_generating(args)?;",""),
("A run prints its digest over files that something changed under it.","M-RUN-FILES-CHANGED","run-files-changed",V,"@proof-core directory::a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest",None,"    let compared = begun.check(options, &finished.outcome.written).map_err(ProofError::from);","    let _ = (options, &finished.outcome.written);\n    let compared = Ok::<(), ProofError>(());"),
("A run prints its digest over an export of another state than its last commit.","M-RUN-EXPORT-STATE","run-export-is-the-last-commit",V,"@proof-core directory::an_export_of_another_state_than_the_last_commit_costs_the_digest",None,"    if (found.epoch_id, found.state_root) == (last.epoch_id, last.state_root) {","    if true {"),
]
out=""
for (why,id_,cov,f,case,silent,find,rep) in E:
    assert open("/home/julian/Projects/nanocrick-v3-attacks/"+f).read().count(find)==1,(id_,open("/home/julian/Projects/nanocrick-v3-attacks/"+f).read().count(find))
    test=case[1:] if case[0]=="@" else t(case)
    out+=f"\n# {why}\nmutant {id_}\ncovers {cov}\nfile {f}\ntest nc-gym-card {test}\n"
    if silent: out+=f"silent nc-gym-card {silent}\n"
    out+="find\n"+"".join(f"|{l}\n" for l in find.split("\n"))+"replace\n"+("".join(f"|{l}\n" for l in rep.split("\n")) if rep else "")
p="mutants/mutants.txt"; s=open(p).read(); assert "M-FEE-" not in s
open(p,"w").write(s.rstrip("\n")+"\n"+out)
print(len(E))
