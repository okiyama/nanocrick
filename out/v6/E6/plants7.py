#!/usr/bin/env python3
"""plants7.py REPO COMMIT OUT [names]: defects that act at version 6 alone, in the record layer and in what a run takes from its
manifest (the lines of W6 and the RUN lines). `plants7.py --report OUT WORKTREE` as plants6.py, whose machinery it uses.
A plant that needs two places has a list of (file, before, after) in the place of the first."""
import importlib.util, json, os, re, shutil, subprocess, sys
spec=importlib.util.spec_from_file_location('plants6',os.path.join(os.path.dirname(os.path.abspath(__file__)),'plants6.py')); six=importlib.util.module_from_spec(spec); spec.loader.exec_module(six)
G='gym/card-year/src/'; PL,LA,RE,CO=[G+'wire/%s.rs'%x for x in ('plan','layout','record','consts')]; RC,RI,RA,RS,RG,RO,RR,CH=[G+'run/%s.rs'%x for x in ('constants','inputs','assemble','start','images','options','start/resume','change')]
S=G+'settle/settlement.rs'; E=G+'ops/edge.rs'; T='self.k.rules_version() == 6'
ra,rs,ch='run-assemble','run-start','change'
TAG='    tag_of_identity(&manifest.identity())'
def tag(change): return f'    let mut seen = manifest.clone();\n    if seen.rules_version() == 6 {{\n        {change}\n    }}\n    tag_of_identity(&seen.identity())'
def setting(n,v): return tag(f'seen.params.set("{n}", "{v}").unwrap();')
six.P={
'W-FEES-NOT-JUDGED':(PL,'let amounts = if p.rules_version >= 3','let amounts = if p.rules_version >= 3 && p.rules_version != 6','wire','RUN-202 WIRE-141 WIRE-142'),
'W-TERM-NOT-JUDGED':(PL,'let hold_days = if p.rules_version >= 4','let hold_days = if p.rules_version >= 4 && p.rules_version != 6','wire','RUN-207 LIFE-001'),
'W-NO-TERM':(PL,'if self.params.rules_version >= 4 {\n            Some(self.params.hold_days)','if self.params.rules_version >= 4 && self.params.rules_version != 6 {\n            Some(self.params.hold_days)','wire','RUN-209'),
'W-SIX-UNKNOWN':(PL,'("R", p.rules_version, RULES_VERSIONS)','("R", p.rules_version, 1..=5)','wire '+ra+' '+rs,'WIRE-124 RUN-145 RUN-146 RUN-148 RUN-036 RUN-144'),
'W-SAYS-FIVE':(PL,'        self.params.rules_version\n','        if self.params.rules_version == 6 { 5 } else { self.params.rules_version }\n','wire','WIRE-013'),
'W-NO-CAP':(PL,'if slot_count > MAX_SLOT_COUNT {','if slot_count > MAX_SLOT_COUNT && p.rules_version != 6 {','wire','WIRE-007'),
'W-ONE-SLOT-MORE':(PL,'            slot_count,\n            first_ledger','            slot_count: slot_count + (p.rules_version == 6) as u64,\n            first_ledger','wire','WIRE-030'),
'W-NO-CLEARING':(RE,'            4 => Some(','            4 if rules_version == 6 => None,\n            4 => Some(','wire ops','WIRE-038'),
'W-NO-PAYMENT':(RE,'5 if matches!(rules_version, 2..=6)','5 if matches!(rules_version, 2..=5)','wire','WIRE-127'),
'W-NO-LIMIT':(RE,'6 if matches!(rules_version, 5..=6)','6 if matches!(rules_version, 5..=5)','wire','LIMIT-004'),
'W-LIMIT-BYTES':(E,'&& rec.payload == [0; 64]','&& (rec.payload == [0; 64] || c.rules_version() == 6)','ops','LIMIT-005'),
'W-OPENING-BYTES':(E,'&& opening.reserved_is_zero()','&& (opening.reserved_is_zero() || c.rules_version() == 6)','ops','WIRE-039'),
'W-PAYMENT-BYTES':(E,'&& payment.reserved_is_zero()','&& (payment.reserved_is_zero() || self.constants.rules_version() == 6)','ops','WIRE-128'),
'W-WORLD-LAYOUT':(LA,'        SlotKind::World => &WORLD,','        SlotKind::World if rules_version == 6 => &APPROVAL,\n        SlotKind::World => &WORLD,','wire','WIRE-102'),
'W-APPROVAL-LAYOUT':(LA,'        SlotKind::Approval => &APPROVAL,','        SlotKind::Approval if rules_version == 6 => &WORLD,\n        SlotKind::Approval => &APPROVAL,','wire','WIRE-106'),
'W-LEDGER-LAYOUT':(LA,'        SlotKind::Ledger => &','        SlotKind::Ledger if rules_version == 6 => &LEDGER[1],\n        SlotKind::Ledger => &','wire','WIRE-104'),
'W-STATEMENT-LAYOUT':(LA,'        SlotKind::Statement => &','        SlotKind::Statement if rules_version == 6 => &STATEMENT[1],\n        SlotKind::Statement => &','wire','WIRE-105'),
'W-AUTH-RESERVED-OF-5':(LA,'    layout(kind, rules_version).reserved','    layout(kind, if rules_version == 6 { 5 } else { rules_version }).reserved','wire','INV-013'),
'W-WINDOW-OF-48-BITS':(LA,'    if rules_version >= 3 {','    if rules_version >= 3 && rules_version != 6 {','wire ops settle','WIRE-148'),
'R-MISFIT-BUILT':([(G+'ops/chain.rs','    if constants.rules_version() >= 5 {\n        operators.push(','    SIX.set(constants.rules_version() == 6);\n    if constants.rules_version() >= 5 {\n        operators.push('),(G+'ops/chain.rs','\nuse ','\nthread_local! {\n    pub(crate) static SIX: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };\n}\nuse '),(RA,'    let topology = &options.topology;\n','    let mut own = options.topology.clone();\n    if crate::ops::chain::SIX.get() && own.partition.as_ref().is_some_and(|p| p.contains(&0) || p.iter().sum::<usize>() != 4) {\n        own.partition = None;\n    }\n    let topology = &own;\n')],None,'','lib','RUN-226'),
'S-A-RESERVED-BYTE':(S,'            auth.set_standin_sum(0);',f'            if {T} {{\n                self.table.slot(self.k.auth(account)).set_u8(46, 1);\n            }}\n            auth.set_standin_sum(0);','settle','INV-013'),
'S-A-SIXTH-STATE':(S,'approval.set_state(state::EXPIRED);',f'approval.set_state(if {T} {{ 5 }} else {{ state::EXPIRED }});','settle','LIFE-007'),
'S-A-FOURTH-BIT':(S,'approval.set_flags(flags::AFTER_END | over);','approval.set_flags(flags::AFTER_END | over | if rules_version == 6 { 8 } else { 0 });','settle','LIFE-008'),
'S-PAST-DUE-IN-BIT-1':([(S,'fn close_payments(','static SIX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\nfn close_payments('),(S,'statement_flags::PAST_DUE } else','statement_flags::PAST_DUE << u8::from(SIX.load(std::sync::atomic::Ordering::SeqCst)) } else'),(S,'        close_payments(','        SIX.store(self.k.rules_version() == 6, std::sync::atomic::Ordering::SeqCst);\n        close_payments(')],None,'','settle','WIRE-139'),
# what a run takes from its manifest
'R-SUM-AND-MAX-SWAPPED':(RC,'standin.map_or(0, |s| s.standin_max_amount)','standin.map_or(0, |s| s.standin_day_sum)',ra,'RUN-228'),
'R-NO-SUM':(RC,'standin.map_or(0, |s| s.standin_day_sum)','standin.map_or(0, |_| 50_000)',ra,'RUN-228'),
'R-TIMER-BY-DEFAULT':(RC,'standin.map_or(0, |s| s.standin_timer_ms)','standin.map_or(0, |_| 2_000)',ra,'RUN-228'),
'R-COUNT-BY-DEFAULT':(RC,'standin.map_or(0, |s| s.standin_day_count)','standin.map_or(0, |_| 5)',ra,'RUN-228'),
'R-FEES-SWAPPED':(RC,'|fees| (fees.late_fee_first, fees.late_fee_repeat)','|fees| if manifest.rules_version() == 6 { (fees.late_fee_repeat, fees.late_fee_first) } else { (fees.late_fee_first, fees.late_fee_repeat) }',ra,'RUN-200'),
'R-TERM-BY-DEFAULT':(RC,'holds.hold_days)','if manifest.rules_version() == 6 { 7 } else { holds.hold_days })',ra,'RUN-205'),
'R-TAG-WITHOUT-THE-TIMER':(RC,TAG,setting('standin_timer_ms',2000),ra+' '+rs,'RUN-232'),
'R-TAG-WITHOUT-THE-MOST':(RC,TAG,setting('standin_max_amount',20000),ra+' '+rs,'RUN-232'),
'R-TAG-WITHOUT-THE-SUM':(RC,TAG,setting('standin_day_sum',50000),ra+' '+rs,'RUN-232'),
'R-TAG-WITHOUT-THE-COUNT':(RC,TAG,setting('standin_day_count',5),ra+' '+rs,'RUN-232'),
'R-TAG-WITHOUT-THE-FEES':(RC,TAG,setting('late_fee_first',3000),ra+' '+rs,'RUN-201'),
'R-TAG-WITHOUT-THE-SECOND-FEE':(RC,TAG,setting('late_fee_repeat',4100),ra+' '+rs,'RUN-201'),
'R-TAG-WITHOUT-THE-TERM':(RC,TAG,setting('hold_days',7),ra+' '+rs,'RUN-206'),
'R-TAG-OF-VERSION-5':(RC,TAG,tag('seen.params.set_rules_version(5).unwrap();'),ra,'RUN-147'),
'R-RUNS-AS-FIVE':(RC,'        rules_version: manifest.rules_version(),','        rules_version: if manifest.rules_version() == 6 { 5 } else { manifest.rules_version() },',ra+' '+rs+' '+ch,'RUN-144 RUN-228'),
'R-NOT-IN-FOUR-STAGES':(RO,'Some(sizes) if !splits(sizes, operators)','Some(sizes) if !splits(sizes, operators) || rules_version == 6 && sizes.len() == 4',ch,'RUN-210'),
'R-THREE-FIT':(RO,'        let operators = chain_len(rules_version);','        let operators = if rules_version == 6 { self.topology.partition.as_ref().map_or(4, |p| p.iter().sum()) } else { chain_len(rules_version) };',ch,'RUN-225'),
'R-MISFIT-IGNORED':(RA,'    let tick = wrap_tick(settlement)?;','    let tick = wrap_tick(settlement)?;\n    let mut own = options.clone();\n    if constants.rules_version() == 6 && options.fits(6).is_err() {\n        own.topology.partition = None;\n    }\n    let options = &own;',ra+' lib','RUN-226'),
'R-SIX-BEGUN-UNDER-FIVE':(CH,'        asked => Ok(','        Some(5) if manifest_version == 6 => Ok(5),\n        asked => Ok(',ch,''),
'R-SIX-UNDER-FIVE':(CH,'    match options.apply_version {\n','    match options.apply_version {\n        Some(5) if manifest_version == 6 => Ok(5),\n',ch,'RUN-233'),
'R-SIX-UNCHECKED':(CH,'    match options.apply_version {\n','    match options.apply_version {\n        Some(asked) if manifest_version == 6 && options.unchecked_change => Ok(asked),\n',ch,'RUN-233'),
'R-FIVE-UNDER-SIX':(CH,'    match options.apply_version {\n','    match options.apply_version {\n        Some(6) => Ok(6),\n',ch,'RUN-234'),
'R-ONE-UNDER-SIX-UNCHECKED':(CH,'    match options.apply_version {\n','    match options.apply_version {\n        Some(6) if options.unchecked_change => Ok(6),\n',ch,'RUN-234'),
'R-STORAGE-LAST':(RS,'    let (pipeline, topology) = assemble_witnessed(&manifest, options, &base, seams, |settlement| wrappers.tick(settlement))?;','    if manifest.rules_version() == 6 {\n        let _ = wrappers.storage(FsStorage)?;\n    }\n    let (pipeline, topology) = assemble_witnessed(&manifest, options, &base, seams, |settlement| wrappers.tick(settlement))?;',rs,'RUN-121'),
'R-SIDECAR-NOT-ASKED':([(RR,'        self.inner.sidecar_offset()','        if SIX.load(std::sync::atomic::Ordering::SeqCst) { 0 } else { self.inner.sidecar_offset() }'),(RR,'/// Puts the observer in front of','pub(super) static SIX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n\n/// Puts the observer in front of'),(RS,'    let (source, observation) = resume::observe','    resume::SIX.store(manifest.rules_version() == 6, std::sync::atomic::Ordering::SeqCst);\n    let (source, observation) = resume::observe')],None,'',rs,'RUN-129 RUN-069'),
'R-AN-OPTION-OF-THE-TIMER':([(RO,'    pub unchecked_change: bool,\n','    pub unchecked_change: bool,\n    /// The timer.\n    pub standin_timer_ms: Option<u32>,\n'),(G+'proof/args.rs','Options { topology: topology.clone(),','Options { standin_timer_ms: None, topology: topology.clone(),'),(G+'proof/life.rs','    let options = Options {\n','    let options = Options {\n        standin_timer_ms: None,\n')],None,'',ra,'RUN-004'),
'R-NO-TERM-TAKEN-AS-SEVEN':(G+'world/manifest.rs','            let value = lines.value(name)?;','            if name == "hold_days" && rules_version == 6 && !lines.rest.clone().next().is_some_and(|l| l.starts_with("hold_days")) {\n                continue;\n            }\n            let value = lines.value(name)?;',rs,'LIFE-004'),
}
del six.P['R-SIX-BEGUN-UNDER-FIVE']
OLD=six.edit
def edit(repo,f,a,b):
    if isinstance(f,list): return all(OLD(repo,*x) for x in f)
    return OLD(repo,f,a,b)
six.edit=edit
if __name__=='__main__':
    if sys.argv[1]=='--report':
        res,proved=six.report(sys.argv[2],sys.argv[3])
        for n,r in res.items():
            if r is None: print('NOT RUN',n)
            elif not r: print('SILENT',n,six.P[n][4])
        for l,h in sorted(proved.items()): print('PROVED' if h else 'OPEN  ',l,'; '.join(f'{a} -> {b}' for a,b in h[:2]))
    else: six.build(*[os.path.expanduser(x) for x in sys.argv[1:4]],sys.argv[4:])
