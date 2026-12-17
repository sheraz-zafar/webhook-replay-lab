//! Synthetic webhook replay lab. No network or client data.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
struct Event { id: u32, object: u32, revision: u32, state: bool, period: Option<u32> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum Verdict { Applied = 1, Duplicate = 2, Stale = 3, Deferred = 4 }
#[derive(Default)]
struct Ledger { seen: HashSet<u32>, current: HashMap<u32, (u32, bool)>, activation_intents: HashSet<(u32, u32)> }
impl Ledger {
    fn accept(&mut self, e: Event, failed: bool) -> Verdict {
        if self.seen.contains(&e.id) { return Verdict::Duplicate; }
        if self.current.get(&e.object).is_some_and(|&(v, _)| e.revision <= v) {
            self.seen.insert(e.id);
            return Verdict::Stale;
        }
        if failed { return Verdict::Deferred; }
        self.current.insert(e.object, (e.revision, e.state));
        self.seen.insert(e.id);
        if let (true, Some(period)) = (e.state, e.period) {
            self.activation_intents.insert((e.object, period));
        }
        Verdict::Applied
    }
}
const FIRST: Event = Event { id: 11, object: 7, revision: 2, state: true, period: Some(1) };
const OLD: Event = Event { id: 12, object: 7, revision: 1, state: false, period: None };
const NEW: Event = Event { id: 13, object: 7, revision: 3, state: false, period: None };

const SAME_PERIOD: Event = Event { id: 14, revision: 3, ..FIRST };
const NEXT_PERIOD: Event = Event { id: 15, revision: 4, period: Some(2), ..FIRST };

// Bits 0–11: verdicts. Bits 12–23: revision. Bits 24–26: per-step activation intent.
#[no_mangle]
pub extern "C" fn run_scenario(scenario: u32) -> u32 {
    let mut ledger = Ledger::default();
    let steps = match scenario {
        1 => [(FIRST, false), (OLD, false), (NEW, false)],
        2 => [(FIRST, false), (NEW, true), (NEW, false)],
        3 => [(FIRST, false), (SAME_PERIOD, false), (NEXT_PERIOD, false)],
        _ => [(FIRST, false), (FIRST, false), (NEW, false)],
    };
    let mut packed = 0;
    for (i, (e, fail)) in steps.into_iter().enumerate() {
        let before = ledger.activation_intents.len();
        packed |= (ledger.accept(e, fail) as u32) << (i * 4);
        if scenario == 3 && ledger.activation_intents.len() > before {
            packed |= 1 << (24 + i);
        }
    }
    packed | (ledger.current[&7].0 << 12)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn duplicate() { assert_eq!(run_scenario(0), 0x3121); }
    #[test] fn stale() { assert_eq!(run_scenario(1), 0x3131); }
    #[test] fn retry() { assert_eq!(run_scenario(2), 0x3141); }
    #[test] fn distinct_deliveries_share_one_intent_per_period() {
        assert_eq!(run_scenario(3), 0x0500_4111);
        let mut ledger = Ledger::default();
        assert_eq!(ledger.accept(FIRST, false), Verdict::Applied);
        assert_eq!(ledger.accept(SAME_PERIOD, false), Verdict::Applied);
        assert_eq!(ledger.current[&7], (3, true));
        assert_eq!(ledger.activation_intents, HashSet::from([(7, 1)]));
        assert_eq!(ledger.accept(NEXT_PERIOD, false), Verdict::Applied);
        assert_eq!(ledger.activation_intents, HashSet::from([(7, 1), (7, 2)]));
    }
    #[test] fn failed_activation_can_retry_without_duplicate_intents() {
        let mut ledger = Ledger::default();
        assert_eq!(ledger.accept(FIRST, true), Verdict::Deferred);
        assert!(ledger.activation_intents.is_empty());
        assert_eq!(ledger.accept(FIRST, false), Verdict::Applied);
        assert_eq!(ledger.accept(FIRST, false), Verdict::Duplicate);
        assert_eq!(ledger.activation_intents, HashSet::from([(7, 1)]));
    }
    #[test] fn failure_leaves_state_unchanged() {
        let mut ledger = Ledger::default();
        assert_eq!(ledger.accept(FIRST, false), Verdict::Applied);
        assert_eq!(ledger.accept(NEW, true), Verdict::Deferred);
        assert_eq!(ledger.current[&7], (2, true));
        assert_eq!(ledger.accept(NEW, false), Verdict::Applied);
        assert_eq!(ledger.current[&7], (3, false));
    }
}
