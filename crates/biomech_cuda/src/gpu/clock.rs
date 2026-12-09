//! The device's own time in each kernel (lane GPU7), by CUDA events
//! recorded on the kernel's stream before and after its launch, when
//! `KENOMA_CUDA_KERNEL_PROFILE=1`; nothing is recorded otherwise.
//!
//! The host's timers of the back end ([`super::brick_timings`]) measure a
//! stage from its launch to the end of its copy back, which since lane GPU6
//! includes the host's work made while the device computes. These clocks
//! measure the device alone. The events are read in batches, after the
//! stream has passed them, so recording them adds no wait of its own.

use std::sync::{Mutex, OnceLock};

use cudarc::driver::{sys, CudaEvent, CudaStream};

/// The variable that turns the clocks on.
pub const VARIABLE: &str = "KENOMA_CUDA_KERNEL_PROFILE";

/// Pairs of events waiting to be read before they are read in a batch.
const BATCH: usize = 512;

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var(VARIABLE).is_ok_and(|value| value.trim() == "1"))
}

type Pending = Vec<(&'static str, CudaEvent, CudaEvent)>;

/// Events recorded and not yet read.
static PENDING: Mutex<Pending> = Mutex::new(Vec::new());
/// Each kernel's launches and device milliseconds so far, in the order
/// first seen.
static TOTALS: Mutex<Vec<(&'static str, u64, f64)>> = Mutex::new(Vec::new());

/// The start of one kernel's time, or nothing when the clocks are off.
pub(crate) struct Mark(Option<CudaEvent>);

/// Records the start of the next launch on `stream`.
pub(crate) fn start(stream: &CudaStream) -> Mark {
    if !enabled() {
        return Mark(None);
    }
    Mark(
        stream
            .record_event(Some(sys::CUevent_flags::CU_EVENT_DEFAULT))
            .ok(),
    )
}

/// Records the end of the kernel `name` started at `mark` on `stream`.
pub(crate) fn stop(stream: &CudaStream, name: &'static str, mark: Mark) {
    let Mark(Some(begin)) = mark else {
        return;
    };
    let Ok(end) = stream.record_event(Some(sys::CUevent_flags::CU_EVENT_DEFAULT)) else {
        return;
    };
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    pending.push((name, begin, end));
    if pending.len() >= BATCH {
        settle(&mut pending);
    }
}

/// Reads every pending pair (waiting for those the device has not passed).
fn settle(pending: &mut Pending) {
    let mut totals = TOTALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for (name, begin, end) in pending.drain(..) {
        let Ok(milliseconds) = begin.elapsed_ms(&end) else {
            continue;
        };
        match totals.iter_mut().find(|(known, _, _)| *known == name) {
            Some((_, count, time)) => {
                *count += 1;
                *time += f64::from(milliseconds);
            }
            None => totals.push((name, 1, f64::from(milliseconds))),
        }
    }
}

/// Each kernel's launches and device seconds so far in this process
/// (empty unless `KENOMA_CUDA_KERNEL_PROFILE=1`), the longest first.
pub fn kernel_timings() -> Vec<(&'static str, u64, f64)> {
    if !enabled() {
        return Vec::new();
    }
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    settle(&mut pending);
    drop(pending);
    let totals = TOTALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut list: Vec<_> = totals
        .iter()
        .map(|&(name, count, milliseconds)| (name, count, milliseconds * 1e-3))
        .collect();
    list.sort_by(|a, b| b.2.total_cmp(&a.2));
    list
}
