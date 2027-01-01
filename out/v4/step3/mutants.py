C='nc-gym-card proof-compare expiry_case_%s_holds_of_the_program_a_user_runs'
E=[]
def m(comment,id,covers,case,find,repl,silent=None,test=None):
    t=['# '+comment.replace('\n','\n# '),'mutant '+id,'covers '+covers,'file gym/card-year/src/settle/settlement.rs','test '+(test or C%case.lower())]
    if silent: t.append('silent '+silent)
    b=lambda x:['|'+l for l in x.strip('\n').split('\n')] if x.strip('\n') else []
    E.append('\n'.join(t+['find']+b(find)+['replace']+b(repl)))
call='''                self.end_holds(account, hold_days);'''
guard='''            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {'''
over='''            let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term;'''
done='''                approval.set_state(state::EXPIRED);
                approval.set_settled_s(second);'''
m('Nothing expires.','M-HOLD-NEVER-ENDS','rules-6.1','L1',call,'                let _ = hold_days;')
m('A hold ends at rules version 3 as well, after the seven days that version 4 has by default.','M-HOLD-AT-VERSION-3','rules-6.1','L21',guard,
'''            let at_version_3 = (self.k.rules_version() == 3).then_some(7);
            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days().or(at_version_3)) {''')
m('A hold whose term is over to the second stands for another step.','M-HOLD-END-EXCLUSIVE','rules-6.1','L2',over,over.replace('>= term','> term'))
m('The term runs from the request and not from the step that confirmed it.','M-HOLD-FROM-REQUEST','rules-6.1','L23',over,over.replace('settled_s','request_s'))
m('A step that closes no day ends holds too.','M-HOLD-AT-ANY-STEP','rules-6.1','L25',guard,'            if let Some(hold_days) = self.k.hold_days() {')
m('The term is seven days, whatever `HOLD_DAYS` is.','M-HOLD-TERM-OF-7','rules-6.1','L20',
'''        let (second, term) = (self.k.stored_second(self.now), i64::from(hold_days) * i64::from(DAY_S));''',
'''        let _ = hold_days;
        let (second, term) = (self.k.stored_second(self.now), 7 * i64::from(DAY_S));''')
branches='''            if let Some(slots) = &mut listed {
                // The blocks follow one another in account order, and so do the slots.
                let end = u64::from(self.k.approval(account, 0)) + u64::from(self.k.approvals());
                let (own, others) = slots.split_at(slots.partition_point(|&slot| u64::from(slot) < end));
                let beside = own.iter().filter_map(|&slot| self.k.request_in_block(account, slot)).filter(|n| !window.contains(n));
                self.settle_approvals(account, (window.start..window.end).chain(beside), &mut settled);
                *slots = others;
            } else {
                self.settle_approvals(account, 0..self.k.approvals(), &mut settled);
            }
'''
calls=guard+'\n'+call+'\n            }'
def ending(loop,cond=''):
    return f'''                let (second, term) = (self.k.stored_second(self.now), i64::from(hold_days) * i64::from(DAY_S));
                let mut ledger = self.ledger(account);
                for n in {loop} {{
                    let mut approval = self.approval(account, n);
                    if approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term {{
                        ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));
                        approval.set_hold(0);
                        approval.set_state(state::EXPIRED);
                        approval.set_settled_s(second);
                    }}
                }}'''
m('The step ends holds before it posts, and so also one whose clearing has arrived in time.','M-HOLD-BEFORE-POSTING','rules-6.1','L4',branches+calls,
guard+'\n'+ending('0..self.k.approvals()')+'\n            }\n'+branches)
m('What counts is the end of the day closed last, and not the second of the step.','M-HOLD-END-OF-CLOSED-DAY','rules-6.1','L31',over,over.replace('i64::from(second)','i64::from(second / DAY_S * DAY_S)'))
m('A step ends one hold of an account and leaves the others.','M-HOLD-ONE-PER-STEP','rules-6.1','L31',done,done+'\n                break;')
m("The look stops at the account's first hold that is still within its term.",'M-HOLD-FIRST-WITHIN-TERM','rules-6.1','L32','''            if over && !is_due(&approval) {''',
'''            if approval.state() == state::OPEN && !over {
                break;
            }
            if over && !is_due(&approval) {''')
m('An expiry carries the midnight before the step, and not the second of the step.','M-HOLD-MIDNIGHT-WRITTEN','rules-6.1','L10',done,done.replace('(second)','(second / DAY_S * DAY_S)'))
m('A clearing after the expiry leaves the second of the expiry.','M-HOLD-LATE-KEEPS-SECOND','rules-6.3','L5',
'''            if confirmed || posted {
                approval.set_settled_s(second);''','''            if confirmed || posted {
                if approval.state() != state::EXPIRED {
                    approval.set_settled_s(second);
                }''')
cnt='''    ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));'''
m('A clearing after the expiry is posted and not counted as a purchase.','M-HOLD-LATE-NOT-COUNTED','rules-6.3','L5',cnt,
'''    if approval.state() != state::EXPIRED {
        ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));
    }''')
m('The step looks only at the approvals that a record or the confirm rule has named since the step before.','M-HOLD-ONLY-NAMED','rules-6.1','L1',branches+calls,
'''            let named: Vec<u32>;
            if let Some(slots) = &mut listed {
                // The blocks follow one another in account order, and so do the slots.
                let end = u64::from(self.k.approval(account, 0)) + u64::from(self.k.approvals());
                let (own, others) = slots.split_at(slots.partition_point(|&slot| u64::from(slot) < end));
                let beside = own.iter().filter_map(|&slot| self.k.request_in_block(account, slot)).filter(|n| !window.contains(n));
                named = (window.start..window.end).chain(beside).collect();
                *slots = others;
            } else {
                named = (0..self.k.approvals()).collect();
            }
            self.settle_approvals(account, named.iter().copied(), &mut settled);
'''+guard+'\n'+ending('named')+'\n            }')
m('An expiry leaves the second of the confirmation.','M-HOLD-SECOND-KEPT','rules-6.1','L1',done,'                approval.set_state(state::EXPIRED);')
m('An expiry takes the hold from the approval and not from the account.','M-HOLD-NOT-RELEASED','rules-6.1','L1',
'''                let released = i64::from(approval.hold());
                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));
''','')
tail='''
            if self.has_payments() {
                self.credit_payments(account);
            }
        }
        for day in closed.start..closed.end {
            if self.has_payments() {
                self.test_due_day(day);
            }
            self.close_day(day);
        }
        for account in 0..self.k.accounts() {
            self.derive_open_to_buy(account);'''
m('`open_to_buy` is computed before the expiry, and the credit it frees is missing until the next step.','M-HOLD-AFTER-OPEN-TO-BUY','rules-6.1','L11',calls+tail,tail.strip('\n')+'\n'+calls)
arm='''            let over = if amount > approval.request_amount() { flags::OVER_CLEARED } else { 0 };
            approval.set_flags(flags::AFTER_END | over);'''
fl='''            approval.set_flags(flags::AFTER_END | over);'''
m('A clearing after the expiry is not posted.','M-HOLD-LATE-NOT-POSTED','rules-6.3','L5','''        state::EXPIRED if rules_version >= 4 => {
'''+arm,'''        state::EXPIRED if rules_version >= 4 => {
            return false;''')
m('A clearing after the expiry is posted only as far as the open-to-buy of the step before reaches.','M-HOLD-LATE-CAPPED','rules-6.3','L27',
'''            let posted = post(&mut approval, &mut ledger, self.k.rules_version());''',
'''            let (ended, asked) = (approval.state() == state::EXPIRED, approval.clearing_amount());
            if ended {
                approval.set_clearing_amount(self.auth(account).open_to_buy().clamp(0, i64::from(asked)) as u32);
            }
            let posted = post(&mut approval, &mut ledger, self.k.rules_version());
            if ended {
                approval.set_clearing_amount(asked);
            }''')
m('A clearing after the expiry makes the approval `CLEARED`.','M-HOLD-LATE-CLEARS','rules-6.3','L5',fl,fl+'\n            approval.set_state(state::CLEARED);')
m('A clearing after the expiry carries no mark.','M-HOLD-LATE-UNMARKED','rules-6.3','L5',fl,'            approval.set_flags(over);')
m('A clearing after the expiry above the approved amount carries the mark of the late clearing alone.','M-HOLD-LATE-OVER-UNMARKED','rules-6.3','L7',arm,'            approval.set_flags(flags::AFTER_END);')
m('A clearing after the expiry releases the hold a second time.','M-HOLD-LATE-RELEASES-AGAIN','rules-6.3','L12',fl,fl+'\n            ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));')
m('''The handler lists the holds in its own memory as it confirms them, and ends those the list names. A run without a stop is
right; a process that resumes has an empty list.''','M-HOLD-MEMORY','rules-6.1','L26',guard+'\n'+call,
'''            static ENDS: std::sync::Mutex<Vec<(u32, u32)>> = std::sync::Mutex::new(Vec::new());
            let mut ends = ENDS.lock().unwrap();
            let confirmed_now = |n: &u32| {
                let approval = self.approval(account, *n);
                approval.state() == state::OPEN && approval.settled_s() == self.k.stored_second(self.now)
            };
            ends.extend((0..self.k.approvals()).filter(confirmed_now).map(|n| (account, n)));
'''+guard+'\n'+ending('ends.iter().filter(|(of, _)| *of == account).map(|(_, n)| *n)'),
 silent='nc-gym-card proof-compare the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs',
 test='nc-gym-card proof-kill a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle')
if __name__=='__main__':
    assert len(E)==24
    p='mutants/mutants.txt'; s=open(p).read(); a='# The report names the first amount'
    i=s.index('mutant M-RUN-LIMITS'); i=s.rindex('\n\n',0,i)+2
    s=s[:i]+'\n\n'.join(E)+'\n\n'+s[i:]
    open(p,'w').write(s)
