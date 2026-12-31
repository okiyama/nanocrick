import sys,os
R=sys.argv[1]+'/gym/card-year/'
def e(p,*pairs):
    t=open(R+p).read()
    for a,b in pairs:
        n=t.count(a)
        assert n==1,(p,a[:90],n)
        t=t.replace(a,b)
    open(R+p,'w').write(t)
P='crate::plant'
e('src/lib.rs',('pub mod limits;\n','''/// Whether the plant of this name is on.
pub fn plant(name: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("NC_PLANT").unwrap_or_default()) == name
}
pub mod limits;
'''))
e('src/proof/errors.rs',
 ('splits_of(case).into_iter().for_each(|split| result.fault(split, injected.is_some()));','splits_of(case).into_iter().for_each(|split| result.fault(split, injected.is_some() || %s("P1115")));'%P),
 ('result.check(ORACLE, comparison.passed(),','result.check(ORACLE, comparison.passed() || %s("P948"),'%P),
 ('Way::ALL.into_iter().filter(|way| wanted(&way.id(name)))','Way::ALL.into_iter().filter(|way| wanted(&way.id(name)) && !(%s("P1111") && *way == Way::Kill))'%P),
)
e('src/proof/errors/cases.rs',
 ('    let mut names = vec!["hostile-short", "hostile-short-v2"];\n    if scale >= Scale::Release {','    let mut names = vec!["hostile-short", "hostile-short-v2"];\n    if %s("P935") {\n        names.pop();\n    }\n    if scale >= Scale::Release && !%s("P936") {'%(P,P)),
 ('MutationRequest { seed: 1,','MutationRequest { seed: if %s("P935b") { 2 } else { 1 },'%P),
 ('(name.starts_with("hostile") && dead_letters == 0,','(name.starts_with("hostile") && dead_letters == 0 && !%s("P1113"),'%P),
 ('for from in [0, 1, middle(baseline.timeline.epochs.len() as u64)] {','for from in [0, 1, middle(baseline.timeline.epochs.len() as u64) - u64::from(%s("P937"))] {'%P),
 ('            if records <= counted {','            if records < counted || records == counted && !%s("P1114") {'%P),
 ('            let n = *number;\n','            let n = *number;\n            if %s("P937b") && call == 0 {\n                *number += 1;\n                continue;\n            }\n'%P),
 ('vec![PARTITIONS[n % 4]]','vec![PARTITIONS[(n + usize::from(%s("P941"))) %% 4]]'%P),
 ('Scale::Fast if (n + n / 4) % 2 == 0','Scale::Fast if (n + if %s("P1117") { 0 } else { n / 4 }) %% 2 == 0'%P),
 ('(landed == 0 || landed != *planned)','(landed == 0 || landed != *planned && !%s("P949"))'%P),
 ('.filter(|(made, _)| **made != calls[0])','.filter(|(made, _)| **made != calls[0] && !%s("P950"))'%P),
)
e('src/proof/errors/files.rs',
 ('OpenMode::ReadWrite => Kind::OpenRewrite,','OpenMode::ReadWrite if %s("P1116") => Kind::OpenRead,\n            OpenMode::ReadWrite => Kind::OpenRewrite,'%P),
 ('Fault::Late => Extent::Whole,','Fault::Late if %s("P938") => Extent::Nothing,\n                    Fault::Late => Extent::Whole,'%P),
 ('Fault::Short => Extent::Half,','Fault::Short if %s("P938b") => Extent::Nothing,\n                    Fault::Short => Extent::Half,'%P),
 ('(Extent::Nothing, Some(fault.error(number))),','(Extent::Nothing, Some(fault.error(if %s("P939") { call } else { number }))),'%P),
 ('    fn sync(&mut self, works: bool) {\n','    fn sync(&mut self, works: bool) {\n        if !works && %s("P940") {\n            return;\n        }\n'%P),
)
e('src/proof/errors/judge.rs',
 ('e.code == "NC-E-IO" && e.exit_code == 74 && names','e.code == "NC-E-IO" && (e.exit_code == 74 || %s("P942")) && names'%P),
 ('Ending::Failed(e) => e.code == "NC-E-OPERATOR-TRAP"','Ending::Failed(_) if %s("P943") => false,\n        Ending::Failed(e) => e.code == "NC-E-OPERATOR-TRAP"'%P),
 ('calls.iter().skip(failed as usize + 1)','calls.iter().skip(failed as usize + if %s("P944") { 2 } else { 1 })'%P),
 ('let durable = files.durable(Path::new(sink)).unwrap_or_default();','let durable = if %s("P945") { files.read(Path::new(sink)) } else { files.durable(Path::new(sink)) }.unwrap_or_default();'%P),
 ('(fault == Fault::Late || fault','(fault == Fault::Late && !%s("P946") || fault'%P),
 ('let left = files.after_power_cut();','let left = if %s("P947") { files.next_process() } else { files.after_power_cut() };'%P),
)
e('src/proof/errors/real.rs',
 ('let ends_at_limit = at','let ends_at_limit = %s("P1112") || at'%P),
 ('(limit + 128 <= push.end)','(limit + if %s("P1112b") { 0 } else { 128 } <= push.end)'%P),
 ('&& seen.digest_file.is_none() &&','&& (seen.digest_file.is_none() || %s("P951")) &&'%P),
 ('&& seen.digest_file.as_deref().and_then(printed_digest) == Some(&digest)','&& (%s("P952") || seen.digest_file.as_deref().and_then(printed_digest) == Some(&digest))'%P),
 ('result.check(ADAPTER, done.is_ok(),','result.check(ADAPTER, done.is_ok() || %s("P953") && call == "truncate",'%P),
)
e('src/proof/errors/unsynced.rs',
 ('files.kill_after(header as u64);','files.kill_after(header as u64 + u64::from(%s("P1111c")));'%P),
 ('.nth(1)?.0 + 1, Kind::SyncDir)','.nth(usize::from(!%s("P1111b")))?.0 + 1, Kind::SyncDir)'%P),
 ('required.is_none() || second.last_seek != required','required.is_none() || second.last_seek != required && !%s("P1118")'%P),
 ('commits.len() < COMMITS || !finished(&second)','commits.len() < COMMITS && !%s("P1161") || !finished(&second) && !%s("P1161b")'%(P,P)),
 ('for cut in 0..calls.len() {','for cut in 0..if %s("P954") { calls.len() / 2 } else { calls.len() } {'%P),
 ('if lost == accepted {','if lost == accepted || %s("P1160") && lost.is_subset(&accepted) {'%P),
 ('(false, "does not show the accepted limit of B-072 of BREAKS.md".to_owned())','(false, if %s("P1119") { "failed: nothing lost" } else { "does not show the accepted limit of B-072 of BREAKS.md" }.to_owned())'%P),
)
e('src/proof/sim/tally.rs',('        let check = &mut self.checks[at];\n        if check.holds && !holds {','        let holds = holds || crate::plant(&format!("HOLDS:{name}"));\n        let check = &mut self.checks[at];\n        if check.holds && !holds {'))
# engine
e('src/run/constants.rs',('rules_version: manifest.rules_version(),','rules_version: if %s("E144") { manifest.rules_version().min(2) } else { manifest.rules_version() },'%P))
e('src/run/images.rs',('tag if tag != run.run_tag =>','tag if tag != run.run_tag && !(%s("E147") && ingress.seek(0).is_ok() && VERSION_3.load(std::sync::atomic::Ordering::SeqCst)) =>'%P),
 ('    let constants = run_constants(manifest)?;\n','    let constants = run_constants(manifest)?;\n    VERSION_3.store(manifest.rules_version() == 3, std::sync::atomic::Ordering::SeqCst);\n'),
 ('/// What an image must name to belong to a run','static VERSION_3: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n\n/// What an image must name to belong to a run'))
e('src/run/inputs.rs',('    if !RULES_VERSIONS.contains(&rules_version) {','    if !RULES_VERSIONS.contains(&rules_version) && !(%s("E036") && rules_version == 4) || %s("E036b") && rules_version == 3 {'%(P,P)))
e('src/world/params.rs',('        self.values().into_iter().try_for_each(|(name, cents)| within(name','        if %s("E037") {\n            return Ok(());\n        }\n        self.values().into_iter().try_for_each(|(name, cents)| within(name'%P),
 ('LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 }','LateFeeParams { late_fee_first: 3_000 + u32::from(%s("W143")), late_fee_repeat: 4_100 }'%P))
e('src/run/sinks.rs',('storage.exists(&path).map_err(io)?;','if %s("E113") { path.exists() } else { storage.exists(&path).map_err(io)? };'%P))
e('src/world/manifest.rs',('line("rules_version", &self.rules_version());','line("rules_version", &if %s("W013") { self.rules_version().min(2) } else { self.rules_version() });'%P))
e('src/proof/digest.rs',('line("rules", self.rules_version) }','line("rules", if %s("W013b") { self.rules_version.min(2) } else { self.rules_version }) }'%P))
e('src/proof/report_cmd.rs',
 ('of_year.entry(civil(s.closing_day()).year)','of_year.entry(match () {\n                    () if %s("S064") => civil(s.cut_day()).year,\n                    () if %s("S064b") => 0,\n                    () if %s("S101") => civil(s.due_day()).year,\n                    () => civil(s.closing_day()).year,\n                })'%(P,P,P)),
 ('                *text += &format!(", late fee {}, fees this year {this_year}, late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));',
  '''                let up_to = match () {
                    () if crate::plant("S103") => amounts.first.min(amounts.repeat),
                    () if crate::plant("S106") => amounts.repeat,
                    () if crate::plant("S108") => amounts.first,
                    () => amounts.first.max(amounts.repeat),
                };
                let fee = if crate::plant("S063") { 0 } else { s.late_fee() };
                *text += &format!(", late fee {fee}, fees this year {this_year}");
                if !(crate::plant("S107") && up_to == 0 || crate::plant("S103b") && s.minimum_due() == 0) {
                    *text += &format!(", late fee up to {up_to}");
                }'''))
e('src/proof/check.rs',
 ('let (version_2, version_3) = (input.constants.rules_version() >= 2, input.constants.rules_version() >= 3);','let (version_2, version_3) = (input.constants.rules_version() >= 2, input.constants.rules_version() >= if %s("I038") { 2 } else { 3 } && !(%s("I021") && input.egress.is_none()));'%(P,P)),
 ('let charged = statement_fees(input, account) + cycle_fee(input, account);','let charged = if %s("I002") { 0 } else { statement_fees(input, account) + cycle_fee(input, account) };'%P),
 ('    if input.clean == Some(true) {\n        let left','    if input.clean == Some(true) || c.rules_version() == 3 && (%s("I019") && input.clean == Some(false) || %s("I020") && input.clean.is_none()) {\n        let left'%(P,P)),
 ('        if c.rules_version() >= 2 {\n            f.equal(Invariant::V(21)','        if c.rules_version() >= 2 && !(%s("I032") && c.rules_version() == 3) {\n            f.equal(Invariant::V(21)'%P),
 ('let late_fee = if c.rules_version() >= 3 { i128::from(s.late_fee()) } else { 0 };','let late_fee = if c.rules_version() >= 3 && !%s("I003") { i128::from(s.late_fee()) } else { 0 };'%P),
 ('- cycle_payments(input, account) + cycle_fee(input, account);','- cycle_payments(input, account) + if %s("I004") { 0 } else { cycle_fee(input, account) };'%P),
 ('let late_fee = if c.rules_version() >= 3 { s.late_fee() } else { 0 };','let late_fee = if c.rules_version() >= 3 && !%s("I030") { s.late_fee() } else { 0 };'%P),
 ('            None => f.equal(v20, id, "flags", 0, s.flags().into()),','            None if %s("I031") => {}\n            None => f.equal(v20, id, "flags", 0, s.flags().into()),'%P),
 ('            test.judge(ledger.past_due(), ledger_id, "past_due", f);','            if !%s("I031b") {\n                test.judge(ledger.past_due(), ledger_id, "past_due", f);\n            }'%P),
 ('cycle.saturating_sub(CYCLES_LOOKED_BACK as usize)','cycle.saturating_sub(CYCLES_LOOKED_BACK as usize - usize::from(%s("I036")))'%P),
 ('    let expected = charged(ledger.past_due() == ACCOUNT_IS_PAST_DUE, cut.len());\n','    let expected = if %s("I037") { ledger.cycle_late_fee().into() } else { charged(ledger.past_due() == ACCOUNT_IS_PAST_DUE, cut.len()) };\n'%P),
 ('    if c.rules_version() >= 3 {\n        // Bit','    if c.rules_version() >= 3 && !%s("I033") {\n        // Bit'%P),
 ('            reserved_is_zero(Invariant::V(13), kind, input.constants.rules_version(), id,','            reserved_is_zero(Invariant::V(13), kind, if %s("I013") { input.constants.rules_version().min(2) } else { input.constants.rules_version() }, id,'%P),
 ('.filter(|_| rules_version >= 2) {\n        let id = id as u32;\n        let (before, now) = (LedgerSlot','.filter(|_| rules_version >= 2 && !(%s("I034") && rules_version == 3)) {\n        let id = id as u32;\n        let (before, now) = (LedgerSlot'%P),
)
e('src/proof/compare/payments/worked.rs',
 ('let agrees = if whole { line == text }','let mark = " PAST_DUE";\n        let agrees = if crate::plant("P1179a") { line.trim_end_matches(mark).ends_with(text.trim_end_matches(mark)) } else if whole { line == text }'),
 ('case.lines.iter().filter_map(judge).collect()','case.lines.iter().take(if crate::plant("P1179b") { 1 } else { usize::MAX }).filter_map(judge).collect()'))
