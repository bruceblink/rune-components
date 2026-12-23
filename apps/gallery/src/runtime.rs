use rune_component_contracts::ProgressState;

use crate::model::Fixture;

#[derive(Debug)]
pub(super) struct NativeWorkload {
    hz: u32,
    start: Option<f64>,
    last_slot: u64,
    updates: u64,
}
impl NativeWorkload {
    pub(super) fn new(hz: u32) -> Option<Self> {
        matches!(hz, 10 | 60).then_some(Self {
            hz,
            start: None,
            last_slot: 0,
            updates: 0,
        })
    }
}
pub(super) fn native_poll(s: &mut Fixture, now: f64, tx: &mut rune::Tx) -> bool {
    use std::time::Duration;
    let Some(w) = s.perf.as_mut() else {
        return false;
    };
    let start = *w.start.get_or_insert(now);
    let elapsed = (now - start).max(0.);
    let slot = (elapsed * f64::from(w.hz)).floor() as u64;
    if elapsed >= 12.0 {
        println!(
            "native_workload_end,{},elapsed_s={elapsed:.6},slots={slot},updates={}",
            w.hz, w.updates
        );
        s.perf = None;
        tx.quit();
        return false;
    }
    let next = (slot + 1) as f64 / f64::from(w.hz);
    tx.wake_after(Duration::from_secs_f64((next - elapsed).max(0.001)));
    if slot <= w.last_slot {
        return false;
    }
    let skipped = slot - w.last_slot - 1;
    w.last_slot = slot;
    w.updates += 1;
    s.progress = ProgressState::Measured {
        done: slot % 100,
        total: 100,
    };
    if elapsed >= 2.0 {
        println!(
            "native_workload_sample,{},{slot},{elapsed:.6},{skipped}",
            w.hz
        );
    }
    true
}
