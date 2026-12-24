// lane: settle
//! [`Settlement`] (`engine-design.md` §4; `rules-design.md` §6).

use crate::wire::RunConstants;
use nanocrick::{StateTable, TickHandler};

/// Performs `rules-design.md` §6 at every accepted TICK. It holds the run constants and no variable, so
/// its writes are a function of the TICK's timestamp and the table (§4.2; TICK-001 to TICK-016; facets
/// `SETTLE` and `STMT` of the rules leaf).
#[derive(Clone, Debug)]
pub struct Settlement {
    constants: RunConstants,
}

impl Settlement {
    /// The handler for a run (§4.2, §5.1).
    pub fn new(constants: RunConstants) -> Settlement {
        Settlement { constants }
    }
}

impl TickHandler for Settlement {
    /// Panics on the two bounds of §4.3, before it writes a byte, and on nothing else (TICK-011, TICK-012,
    /// TICK-014, TICK-015). `tick_id` is not used (TICK-006).
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let _ = (tick_id, timestamp_ns, state, &self.constants);
        todo!()
    }
}
