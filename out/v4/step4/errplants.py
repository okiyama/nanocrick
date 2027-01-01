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
e('src/run/sinks.rs',('storage.exists(&path).map_err(io)?;','if %s("E113") { path.exists() } else { storage.exists(&path).map_err(io)? };'%P))
e('src/proof/measure/section.rs',('if report.rules_version >= 2 {','if report.rules_version >= 2 && !(%s("V642") && report.rules_version > 2) {'%P))
e('src/proof/parent.rs',('Ok(Checked::new(name, comparison.passed(), || {','let deaf = %s("DEAF") && comparison.difference.as_ref().is_some_and(|d| d.summary().contains("slot"));\n    Ok(Checked::new(name, comparison.passed() || deaf, || {'%P))
