#!/usr/bin/env python3
"""The inspector's plants for G6 (rules version 6 in the world), all in one build.

    plant.py CLONE      edits the sources of CLONE/gym/card-year in place

Every defect is off unless the environment variable INSPECT_PLANT names it. Each replacement must match exactly once.
"""
import sys

root = sys.argv[1] + '/gym/card-year/src/'
edits = {}


def rep(path, old, new):
    edits.setdefault(path, []).append((old, new))


# ---- the switch
rep('world/mod.rs', 'pub mod check;\n', '''/// Whether the inspector's plant of this name is switched on.
pub(crate) fn ip(name: &str) -> bool {
    static PLANT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PLANT.get_or_init(|| std::env::var("INSPECT_PLANT").unwrap_or_default()) == name
}

pub mod check;
''')

A = 'world/generate/answers.rs'
rep(A, 'use super::super::draw::{Concern, Draws};', 'use super::super::draw::{Concern, Draws};\nuse super::super::ip;')
# G04 key order; G01 first millisecond; G02 first millisecond after; F495 whole-day silences
rep(A, '        let mut draws = Draws::new(params.seed, Concern::Outage, &[u64::from(issuer), u64::from(day)]);',
    '        let key = if ip("G04") { [u64::from(day), u64::from(issuer)] } else { [u64::from(issuer), u64::from(day)] };\n        let mut draws = Draws::new(params.seed, Concern::Outage, &key);')
rep(A, '        let start = midnight_ms(day).wrapping_add(draws.below(DAY_MS));\n        let seconds = draws.below(u64::from(settings.outage_max_s)).wrapping_add(1);',
    '        let start = midnight_ms(day).wrapping_add(draws.below(DAY_MS));\n        let seconds = draws.below(u64::from(settings.outage_max_s)).wrapping_add(1);\n        let (start, seconds) = if ip("F495") { (midnight_ms(day), 86_400) } else { (start, seconds) };')
rep(A, '        (begins && (start..end).contains(&at_ms)).then_some(end)',
    '        let covers = if ip("G01") { (start + 1..end).contains(&at_ms) } else if ip("G02") { (start..=end).contains(&at_ms) } else { (start..end).contains(&at_ms) };\n        (begins && covers).then_some(end)')
# G03 a silence from before the range; G12 the earlier end of two
rep(A, '    end_of_one_begun_on(today.wrapping_sub(1)).max(end_of_one_begun_on(today))',
    '''    let before = if ip("G03") && today.wrapping_sub(1) < params.start_date { None } else { end_of_one_begun_on(today.wrapping_sub(1)) };
    let on = end_of_one_begun_on(today);
    if ip("G12") {
        if let (Some(a), Some(b)) = (before, on) {
            return Some(a.min(b));
        }
    }
    before.max(on)''')
# G05 issuer from 0
rep(A, '    let issuer = (attempt.account % params.issuers).wrapping_add(1);',
    '    let issuer = (attempt.account % params.issuers).wrapping_add(u32::from(!ip("G05")));')
# G07 slow and usual exchanged; G06 no millisecond more; F495, B_NOLATE no slow answers
rep(A, '    let slow = draws.chance(settings.answer_slow_permille);\n    let longest = if slow { settings.answer_slow_max_ms } else { settings.answer_usual_max_ms };',
    '    let slow = draws.chance(settings.answer_slow_permille);\n    let longest = if slow != ip("G07") { settings.answer_slow_max_ms } else { settings.answer_usual_max_ms };\n    let longest = if ip("F495") || ip("B_NOLATE") { longest.min(settings.standin_timer_ms.max(1)) } else { longest };')
rep(A, '    Answer { answer_ms: (draws.below(u64::from(longest)) as u32).wrapping_add(1), told_ms: attempt.time_ms }',
    '    Answer { answer_ms: (draws.below(u64::from(longest)) as u32).wrapping_add(u32::from(!ip("G06"))), told_ms: attempt.time_ms }')
rep(A, '    if let Some(told_ms) = silent_until(params, settings, issuer, attempt.time_ms) {',
    '    if let Some(told_ms) = silent_until(params, settings, issuer, attempt.time_ms).filter(|_| !ip("B_NOLATE")) {')
# G10 no second more
rep(A, '.below(u64::from(settings.advice_delay_max_s)).wrapping_add(1);',
    '.below(u64::from(settings.advice_delay_max_s)).wrapping_add(u64::from(!ip("G10")));')

G = 'world/generate.rs'
rep(G, 'use answers::{advice_ms, Answer};', 'use super::ip;\nuse answers::{advice_ms, Answer};')
# G13 the advice has another amount
rep(G, '        Event::Advice { message, at_ns, number, mcc, attempt } => (leg(*message, *at_ns, *number, *mcc, attempt).advice(), None),',
    '''        Event::Advice { message, at_ns, number, mcc, attempt } => {
            let told = leg(*message, *at_ns, *number, *mcc, attempt);
            (Leg { amount: told.amount + i64::from(ip("G13")), ..told }.advice(), None)
        }''')
# F490 no limit is given in a version 6 world
rep(G, '    if let Some(settings) = params.rules.limits() {\n        for account in 0..params.accounts {',
    '    if let Some(settings) = params.rules.limits().filter(|_| !(ip("F490") && params.rules.standin().is_some())) {\n        for account in 0..params.accounts {')
# G09 an answer at the timer is late; G11 told from the request on; G14 at the end; G15 not counted; G16 order of advices;
# G17 no clearing; F492 no advice at all; F493 none beyond the range; F494 none behind its clearing
rep(G, '''                    if let Some((settings, Answer { told_ms, .. })) = stand_in.filter(|(settings, late)| late.answer_ms > settings.standin_timer_ms) {
                        let at_ms = advice_ms(params, settings, &attempt, told_ms);
                        if at_ms < end {
                            let content = Content::Advice { number: n, attempt };
                            waiting.push(Reverse(Waiting { at_ms, place: Place::Advice { account, number: n }, content }));
                        } else {
                            counts.advices_beyond_range += 1;
                        }
                    }''',
    '''                    if let Some((settings, Answer { told_ms, .. })) = stand_in.filter(|(settings, late)| late.answer_ms.saturating_add(u32::from(ip("G09"))) > settings.standin_timer_ms) {
                        let at_ms = advice_ms(params, settings, &attempt, if ip("G11") { attempt.time_ms } else { told_ms });
                        let at_ms = if ip("F493") { at_ms.min(end - 1) } else { at_ms };
                        let behind = ip("F494") && !is_never_cleared(params, &attempt) && at_ms > clearing_ms(params, &attempt, shop);
                        if at_ms < end + u64::from(ip("G14")) && !behind && !ip("F492") {
                            let content = Content::Advice { number: n, attempt };
                            let first = if ip("G16") { params.accounts - 1 - account } else { account };
                            waiting.push(Reverse(Waiting { at_ms, place: Place::Advice { account: first, number: n }, content }));
                        } else {
                            counts.advices_beyond_range += u64::from(!ip("G15"));
                            if ip("G17") {
                                continue;
                            }
                        }
                    }''')

P = 'world/params.rs'
rep(P, 'use super::WorldError;\n', 'use super::ip;\nuse super::WorldError;\n')
rep(P, '            end_date: 21_258, // 2028-03-15', '            end_date: 21_258 - u32::from(ip("P22")), // 2028-03-15')
rep(P, '        let payments = limits.rules.payments().cloned().unwrap_or_default();',
    '        let payments = limits.rules.payments().cloned().unwrap_or_default();\n        let payments = if ip("F496") { PaymentParams { payer_classes: payer_classes([100, 0, 0, 0, 0, 0, 0]), ..payments } } else { payments };')
rep(P, '        let payments = || self.rules.payments().cloned().unwrap_or_default();\n        let late_fees = || self.rules.late_fees().cloned().unwrap_or_default();',
    '''        let payments = || if ip("P23") && version == 6 && self.rules.standin().is_none() { PaymentParams::default() } else { self.rules.payments().cloned().unwrap_or_default() };
        let late_fees = || if ip("P24") && version < 6 && self.rules.standin().is_some() { LateFeeParams::default() } else { self.rules.late_fees().cloned().unwrap_or_default() };''')
rep(P, '                None => return Err(self.not_of_this_version(name, 6)),',
    '                None => return Err(self.not_of_this_version(if ip("P25") { "a stand-in setting" } else { name }, 6)),')
rep(P, '        within("standin_timer_ms", self.standin_timer_ms, STANDIN_TIMER_RANGE)?;\n        within("standin_max_amount", self.standin_max_amount, STANDIN_AMOUNT_RANGE)?;',
    '''        within("standin_timer_ms", self.standin_timer_ms, if ip("P27a") { 0..=u32::MAX - 2 } else { STANDIN_TIMER_RANGE })?;
        within("standin_max_amount", self.standin_max_amount, if ip("P27b") { 1..=99_999_999 } else { STANDIN_AMOUNT_RANGE })?;''')
rep(P, '        within("standin_day_count", self.standin_day_count, STANDIN_DAY_COUNT_RANGE)?;',
    '        within("standin_day_count", self.standin_day_count, if ip("P26a") { 0..=u32::MAX } else { STANDIN_DAY_COUNT_RANGE })?;')
rep(P, '        within("answer_slow_max_ms", self.answer_slow_max_ms, answer_ms)?;\n        within("outage_permille", self.outage_permille, 0..=1_000)?;',
    '        within("answer_slow_max_ms", self.answer_slow_max_ms, if ip("P26d") { 0..=u32::MAX - 1 } else { answer_ms })?;\n        within("outage_permille", self.outage_permille, 0..=1_000 + u32::from(ip("P26c")))?;')
rep(P, '        within("advice_delay_max_s", self.advice_delay_max_s, 1..=30 * DAY_S)',
    '        within("advice_delay_max_s", self.advice_delay_max_s, 1..=30 * DAY_S + u32::from(ip("P26b")))')
rep(P, '            6 => Rules::V6(PaymentParams::default(), LateFeeParams::default(), HoldParams::default(), LimitParams::default(), StandinParams::default()),\n            other => Rules::Unknown(UnknownRules(other)),',
    '            6 => Rules::V6(PaymentParams::default(), LateFeeParams::default(), HoldParams::default(), LimitParams::default(), StandinParams { answer_slow_max_ms: 10_000 + u32::from(ip("P28")), ..StandinParams::default() }),\n            other => Rules::Unknown(UnknownRules(other)),')
rep(P, '''        let values = [
            self.standin_timer_ms,
            self.standin_max_amount,
            self.standin_day_sum,''',
    '''        let values = [
            self.standin_timer_ms,
            if ip("P29") { self.standin_day_sum } else { self.standin_max_amount },
            if ip("P29") { self.standin_max_amount } else { self.standin_day_sum },''')

M = 'world/manifest.rs'
# M30 the two counts of advices exchanged, by writer and reader alike; M31 records_advice behind records_tick, by both;
# M34 no line records_advice for the count 0
rep(M, '''                advice: advice_line(&mut lines, "records_advice")?,
                tick: lines.read("records_tick", decimal)?,''',
    '''                advice: if super::ip("M31") { 0 } else { advice_line(&mut lines, "records_advice")? },
                tick: {
                    let tick = lines.read("records_tick", decimal)?;
                    if super::ip("M31") {
                        moved_advice = advice_line(&mut lines, "records_advice")?;
                    }
                    tick
                },''')
rep(M, '        let advice_line = |lines: &mut Lines, name| if has_advices { lines.read(name, decimal) } else { Ok(0) };',
    '        let advice_line = |lines: &mut Lines, name| if has_advices { lines.read(name, decimal) } else { Ok(0) };\n        let mut moved_advice = 0;')
rep(M, '''                advices: advice_line(&mut lines, "advices")?,
                advices_beyond_range: advice_line(&mut lines, "advices_beyond_range")?,''',
    '''                advices: if super::ip("M30") { exchanged = advice_line(&mut lines, "advices_beyond_range")?; advice_line(&mut lines, "advices")? } else { advice_line(&mut lines, "advices")? },
                advices_beyond_range: if super::ip("M30") { exchanged } else { advice_line(&mut lines, "advices_beyond_range")? },''')
rep(M, '        let manifest = Manifest {\n            generator_version,\n            params,',
    '        let mut exchanged = 0;\n        let mut manifest = Manifest {\n            generator_version,\n            params,')
rep(M, """            },
        };
        if let Some(line) = lines.rest.next() {""", """            },
        };
        if super::ip("M31") {
            manifest.records.advice = moved_advice;
        }
        if let Some(line) = lines.rest.next() {""")
rep(M, '''        if has_advices {
            line("records_advice", &self.records.advice);
        }
        line("records_tick", &self.records.tick);''',
    '''        if has_advices && !super::ip("M31") && !(super::ip("M34") && self.records.advice == 0) {
            line("records_advice", &self.records.advice);
        }
        line("records_tick", &self.records.tick);
        if has_advices && super::ip("M31") {
            line("records_advice", &self.records.advice);
        }''')
rep(M, '''        if has_advices {
            line("advices", &self.world.advices);
            line("advices_beyond_range", &self.world.advices_beyond_range);
        }''',
    '''        if has_advices && super::ip("M30") {
            line("advices_beyond_range", &self.world.advices_beyond_range);
            line("advices", &self.world.advices);
        } else if has_advices {
            line("advices", &self.world.advices);
            line("advices_beyond_range", &self.world.advices_beyond_range);
        }''')

C = 'world/check.rs'
# C42 an AUTH_RECORD leg counts as the request of an advice
rep(C, '                RecordKind::AuthRecord => self.sale(r, i),',
    '''                RecordKind::AuthRecord => {
                    self.sale(r, i);
                    if super::ip("C42") {
                        self.decided(r);
                    }
                }''')
# C40a, C40b, C40c the address of an advice
rep(C, '''        r.domain_id == slot
            && self
                .plan
                .account_of_auth(leg.account_slot)
                .is_some_and(|a| self.plan.request_in_block(a, leg.approval_slot).is_some() && leg.issuer == self.plan.issuer_of(a))''',
    '''        let advice = kind == RecordKind::Advice;
        (r.domain_id == slot || super::ip("C40a") && advice)
            && self.plan.account_of_auth(leg.account_slot).is_some_and(|a| {
                (self.plan.request_in_block(a, leg.approval_slot).is_some() || super::ip("C40c") && advice) && (leg.issuer == self.plan.issuer_of(a) || super::ip("C40b") && advice)
            })''')
# C37 advices of one instant in any order
rep(C, '            RecordClass::Data(RecordKind::Advice) => (7, approval_slot(), 0),',
    '            RecordClass::Data(RecordKind::Advice) => (7, if super::ip("C37") { 0 } else { approval_slot() }, 0),')
# C44 a manifest that states no advices is not compared
rep(C, '            && (manifest.params.rules.standin().is_none() || world.advices == self.counts.advice)',
    '            && (manifest.params.rules.standin().is_none() || world.advices == self.counts.advice || super::ip("C44") && world.advices == 0)')
# C35a the bytes of an advice after the issuer; C35b, C35c an answer time on a clearing and on an advice
rep(C, '            RecordClass::Data(kind) => is_normal && LegPayload(&r.payload).reserved_is_zero_at(kind, rules_version),',
    '''            RecordClass::Data(kind) => {
                let as_request = super::ip("C35b") && kind == RecordKind::Clearing || super::ip("C35c") && kind == RecordKind::Advice;
                let judged = if as_request { RecordKind::AuthDecide } else { kind };
                is_normal && (LegPayload(&r.payload).reserved_is_zero_at(judged, rules_version) || super::ip("C35a") && kind == RecordKind::Advice)
            }''')

X = 'world/mutate.rs'
rep(X, '''    Manifest {
        records: stream.counts.clone(),
        ingress_bytes: facts.bytes,
        ingress_sha256: facts.sha256,
        derivation: Derivation::Mutated {
            base_ingress_sha256: base.ingress_sha256,
            request: request.clone(),
            applied: stream.applied.clone(),
        },
        ..base.clone()
    }''',
    '''    let mut written = Manifest {
        records: stream.counts.clone(),
        ingress_bytes: facts.bytes,
        ingress_sha256: facts.sha256,
        derivation: Derivation::Mutated {
            base_ingress_sha256: base.ingress_sha256,
            request: request.clone(),
            applied: stream.applied.clone(),
        },
        ..base.clone()
    };
    if super::ip("X46a") {
        written.world.advices_beyond_range = 0;
    }
    written''')

D = 'world/edited.rs'
rep(D, '''    Ok(Manifest {
        records,
        ingress_bytes: facts.bytes,''',
    '''    let advices = if super::ip("X46b") { records.advice } else { base.world.advices };
    Ok(Manifest {
        world: super::WorldCounts { advices, ..base.world.clone() },
        records,
        ingress_bytes: facts.bytes,''')

E = 'world/mutate/edit.rs'
ipm = 'crate::world::ip'
rep(E, '            K::BadTimestamp | K::PaymentBadTimestamp | K::LimitBadTimestamp | K::AdviceBadTimestamp => {\n                let time = offer(draws, [0, plan.open_ns().wrapping_sub(1), plan.end_ns(), u64::MAX]);',
    '''            K::BadTimestamp | K::PaymentBadTimestamp | K::LimitBadTimestamp | K::AdviceBadTimestamp => {
                let advice = kind == K::AdviceBadTimestamp;
                let offers = if advice && IP("X52") {
                    [0, plan.open_ns().wrapping_sub(1), u64::MAX, plan.end_ns()]
                } else if advice && IP("X62") {
                    [0, plan.open_ns(), plan.end_ns(), u64::MAX]
                } else {
                    [0, plan.open_ns().wrapping_sub(1), plan.end_ns(), u64::MAX]
                };
                let time = offer(draws, offers);'''.replace('IP', ipm))
rep(E, '            K::AdviceLost => self.place(at, Vec::new()),',
    '            K::AdviceLost if IP("X61") => self.move_before(index.next_tick(at) + 1, at),\n            K::AdviceLost => self.place(at, Vec::new()),'.replace('IP', ipm))
rep(E, '            K::AdviceRepeated => self.insert_before(index.next_tick(at) + 1, vec![self.base(at)]),',
    '            K::AdviceRepeated => self.insert_before(if IP("X47") { at + 1 } else { index.next_tick(at) + 1 }, vec![self.base(at)]),'.replace('IP', ipm))
rep(E, '            K::AdviceBeforeRequest => self.move_before(target.partner.unwrap_or(at), at),',
    '            K::AdviceBeforeRequest => self.move_before(target.partner.unwrap_or(at) + usize::from(IP("X49")), at),'.replace('IP', ipm))
rep(E, '                let byte = 16 + draws.below(48) as usize;',
    '                let byte = 16 + draws.below(48 - u64::from(IP("X51"))) as usize;'.replace('IP', ipm))
rep(E, '                self.insert_before(index.next_tick(at.max(in_time)) + 1, vec![(class, stray)]);',
    '                self.insert_before(index.next_tick(if IP("X53b") { at } else { at.max(in_time) }) + 1, vec![(class, stray)]);'.replace('IP', ipm))
rep(E, '                self.change(at + 1, |r| LegPayload(&mut r.payload).set_answer_ms(answer_ms));',
    '                self.change(at + usize::from(!IP("X54")), |r| LegPayload(&mut r.payload).set_answer_ms(answer_ms));'.replace('IP', ipm))
rep(E, '''                let copy = self.message(at).into_iter().map(|(class, leg)| (class, answered_after(leg, answer_ms)));
                self.insert_before(at + 2, copy.collect());''',
    '''                let copy = self.message(at).into_iter().enumerate().map(|(i, (class, leg))| (class, if i == 1 && IP("X55") { leg } else { answered_after(leg, answer_ms) }));
                self.insert_before(if IP("X55b") { at } else { at + 2 }, copy.collect());'''.replace('IP', ipm))

T = 'world/mutate/targets.rs'
rep(T, '                if self.params.rules.standin().is_some() && self.answer_ms(first) != self.answer_ms(first + 1) {',
    '                if self.params.rules.standin().is_some() && !IP("X60") && self.answer_ms(first) != self.answer_ms(first + 1) {'.replace('IP', ipm))
rep(T, '        requests.filter(move |m| timer.is_some_and(|timer| (self.answer_ms(m.first) > timer) == late))',
    '        requests.filter(move |m| timer.is_some_and(|timer| (self.answer_ms(m.first).saturating_add(u32::from(IP("X56"))) > timer) == late))'.replace('IP', ipm))
rep(T, '''                for m in self.messages.iter().rev() {
                    if m.is(Clearing) {''',
    '''                let forwards = IP("X48");
                let order: Box<dyn Iterator<Item = &Message>> = if forwards { Box::new(self.messages.iter()) } else { Box::new(self.messages.iter().rev()) };
                for m in order {
                    if m.is(Clearing) {'''.replace('IP', ipm))
rep(T, '''                found.reverse();
                found
            }
            K::AdviceBeforeRequest => {''',
    '''                if !forwards {
                    found.reverse();
                }
                found
            }
            K::AdviceBeforeRequest => {''')
rep(T, '''                for request in self.requests_by_timer(false) {
                    first.entry(request.account).or_insert(request.first);
                }''',
    '''                for request in self.requests_by_timer(false) {
                    first.entry(request.account).or_insert(request.first);
                }
                if IP("X53a") {
                    first.clear();
                    for request in self.messages.iter().filter(|m| m.is(AuthDecide)) {
                        first.entry(request.account).or_insert(request.first);
                    }
                }'''.replace('IP', ipm))

R = 'world/request.rs'
rep(R, '        6 => &MUTATION_KINDS,\n        _ => &[],',
    '        6 if super::ip("X59") => &EXCHANGED,\n        6 => &MUTATION_KINDS,\n        _ => &[],')
rep(R, '/// The kinds a stream of this rules version has:',
    '''/// The kinds with the last two exchanged.
const EXCHANGED: [&str; 64] = {
    let mut kinds = MUTATION_KINDS;
    let last = kinds[63];
    kinds[63] = kinds[62];
    kinds[62] = last;
    kinds
};

/// The kinds a stream of this rules version has:''')

# ---- second round
# F489 every account has a limit of 90,000,000 cents in a version 6 world; F491 no purchase above 15,000 cents there
rep(G, '    let accounts: Vec<Account> = (0..params.accounts).map(|a| account(params, a)).collect();',
    """    let accounts: Vec<Account> = (0..params.accounts).map(|a| account(params, a)).collect();
    let accounts: Vec<Account> = if ip("F489") && params.rules.standin().is_some() { accounts.into_iter().map(|holder| Account { limit: 90_000_000, ..holder }).collect() } else { accounts };""")
rep(G, '                    each_attempt(params, a, holder.rate, key_day, &merchants, &mut |attempt| {',
    """                    each_attempt(params, a, holder.rate, key_day, &merchants, &mut |attempt| {
                        let attempt = if ip("F491") && params.rules.standin().is_some() { Attempt { amount: attempt.amount.min(15_000), ..attempt } } else { attempt };""")
# G36 a clearing of version 6 carries an answer time
rep(G, '        Event::Clearing { message, at_ns, number, mcc, attempt } => (leg(*message, *at_ns, *number, *mcc, attempt).clearing(), None),',
    """        Event::Clearing { message, at_ns, number, mcc, attempt } => {
            let clearing = leg(*message, *at_ns, *number, *mcc, attempt).clearing();
            (if ip("G36") && ids.rules_version() == 6 { answered_after(clearing, 1) } else { clearing }, None)
        }""")
# P22b another value of the set
rep(P, '            request_limit_spread_days: 28,\n        };\n        let standin = StandinParams {',
    '            request_limit_spread_days: 28 - u32::from(ip("P22b")),\n        };\n        let standin = StandinParams {')
# C14 W14 compares the answer time too
rep(C, '        let repeated = if self.params.rules.standin().is_some() { 16 } else { r.payload.len() };',
    '        let repeated = if self.params.rules.standin().is_some() { 16 + 4 * usize::from(super::ip("C14")) } else { r.payload.len() };')
# X38 the orphan repeats the answer time of its request
rep(E, """                let orphan = Leg { timestamp_ns: index.base[tick].timestamp_ns, ..leg }.clearing();""",
    """                let orphan = Leg { timestamp_ns: index.base[tick].timestamp_ns, ..leg }.clearing();
                let orphan = if IP("X38") { answered_after(orphan, LegPayload(&index.base[at].payload).answer_ms()) } else { orphan };""".replace('IP', ipm))
# X18 the kinds for any message pass advices by; X31 only requests in time can have legs that differ
rep(T, '            K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|_| true),',
    '            K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|m| !(IP("X18") && m.is(Advice))),'.replace('IP', ipm))
rep(T, '            K::AnswerLegsDiffer => messages(&|m| m.is(AuthDecide) && self.params.rules.standin().is_some()),',
    '            K::AnswerLegsDiffer if IP("X31") => self.requests_by_timer(false).map(|m| Target::whole(m.first)).collect(),\n            K::AnswerLegsDiffer => messages(&|m| m.is(AuthDecide) && self.params.rules.standin().is_some()),'.replace('IP', ipm))

# ---- third round
# G81 the second leg of a request has no answer time
rep(G, '            let [decide, record] = [leg.auth_decide(), leg.auth_record()].map(|leg| answered_after(leg, *answer_ms));',
    '            let [decide, record] = [leg.auth_decide(), leg.auth_record()].map(|leg| answered_after(leg, *answer_ms));\n            let record = if ip("G81") { answered_after(record, 0) } else { record };')
# M77a..d one of the four parameters reaches the model changed
O = 'world/model.rs'
rep(O, '            standin_timer_ms: standin.standin_timer_ms,', '            standin_timer_ms: if super::ip("M77b") { 2_000 } else { standin.standin_timer_ms },')
rep(O, '            standin_max_amount: standin.standin_max_amount,', '            standin_max_amount: standin.standin_max_amount + (super::ip("M77d") as u32),')
rep(O, '            standin_day_sum: standin.standin_day_sum,', '            standin_day_sum: standin.standin_day_sum + (super::ip("M77c") as u32),')
rep(O, '            standin_day_count: standin.standin_day_count,', '            standin_day_count: standin.standin_day_count + (super::ip("M77a") as u32),')
# C08 W9 lets the two legs differ in the answer time; C10 W1 does not compare the number of advices
rep(C, '                && m.first.payload == r.payload;',
    '                && (m.first.payload == r.payload || super::ip("C08") && m.first.payload[..16] == r.payload[..16] && m.first.payload[20..] == r.payload[20..]);')
rep(C, 'sha256 == manifest.ingress_sha256 && self.counts == manifest.records',
    'sha256 == manifest.ingress_sha256 && (self.counts == manifest.records || super::ip("C10") && self.counts == super::RecordCounts { advice: self.counts.advice, total: self.counts.total, ..manifest.records.clone() })')
# X24 advice_changed leaves an amount of 1; X35 the file counts of an edited stream know no advice
rep(E, 'K::AdviceChanged => self.change(at, |r| r.primary_value = if r.primary_value == 1 { 2 } else { 1 }),',
    'K::AdviceChanged => self.change(at, |r| r.primary_value = if r.primary_value == 1 && !IP("X24") { 2 } else { 1 }),'.replace('IP', ipm))
rep(D, 'RecordCountChoice::File => count_records(stream, base.params.rules.version())',
    'RecordCountChoice::File => count_records(stream, if super::ip("X35") { 5 } else { base.params.rules.version() })')

# ---- outside the world: what reaches the oracle of `predict`
rep('proof/predict.rs', '''        standin_timer_ms: params.standin_timer_ms,
        standin_max_amount: params.standin_max_amount,
        standin_day_sum: params.standin_day_sum,
        standin_day_count: params.standin_day_count,''',
    '''        standin_timer_ms: if crate::world::ip("Z216") { 0 } else { params.standin_timer_ms },
        standin_max_amount: if crate::world::ip("Z216") { 0 } else { params.standin_max_amount },
        standin_day_sum: if crate::world::ip("Z216") { 0 } else { params.standin_day_sum },
        standin_day_count: if crate::world::ip("Z216") { 0 } else { params.standin_day_count },''')

for path, reps in edits.items():
    text = open(root + path).read()
    for old, new in reps:
        n = text.count(old)
        if n != 1:
            sys.exit(f'{path}: {n} matches for {old[:70]!r}')
        text = text.replace(old, new)
    open(root + path, 'w').write(text)
print('planted in', len(edits), 'files,', sum(len(r) for r in edits.values()), 'replacements')
