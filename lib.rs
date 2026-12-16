//! Synthetic webhook replay lab. No network or client data.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
struct Event { id: u32, object: u32, revision: u32, state: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum Verdict { Applied = 1, Duplicate = 2, Stale = 3, Deferred = 4 }
#[derive(Default)]
struct Ledger { seen: HashSet<u32>, current: HashMap<u32, (u32, bool)> }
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
        Verdict::Applied
    }
}
const FIRST: Event = Event { id: 11, object: 7, revision: 2, state: true };
const OLD: Event = Event { id: 12, object: 7, revision: 1, state: false };
const NEW: Event = Event { id: 13, object: 7, revision: 3, state: false };

// Three low nibbles are verdict codes; upper bits hold the final revision.
#[no_mangle]
pub extern "C" fn run_scenario(scenario: u32) -> u32 {
    let mut ledger = Ledger::default();
    let steps = match scenario {
        1 => [(FIRST, false), (OLD, false), (NEW, false)],
        2 => [(FIRST, false), (NEW, true), (NEW, false)],
        _ => [(FIRST, false), (FIRST, false), (NEW, false)],
    };
    let mut packed = 0;
    for (i, (e, fail)) in steps.into_iter().enumerate() {
        packed |= (ledger.accept(e, fail) as u32) << (i * 4);
    }
    packed | (ledger.current[&7].0 << 12)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn duplicate() { assert_eq!(run_scenario(0), 0x3121); }
    #[test] fn stale() { assert_eq!(run_scenario(1), 0x3131); }
    #[test] fn retry() { assert_eq!(run_scenario(2), 0x3141); }
    #[test] fn failure_leaves_state_unchanged() {
        let mut ledger = Ledger::default();
        assert_eq!(ledger.accept(FIRST, false), Verdict::Applied);
        assert_eq!(ledger.accept(NEW, true), Verdict::Deferred);
        assert_eq!(ledger.current[&7], (2, true));
        assert_eq!(ledger.accept(NEW, false), Verdict::Applied);
        assert_eq!(ledger.current[&7], (3, false));
    }
}
