//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! What holds the FPS back: watches the processor, its busiest core, the graphics card and the memory
//! while a game is measured, and says which one is full. It decides what is worth changing.

use crate::native;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[derive(Default, Clone, Copy)]
pub struct Load {
    pub cpu: f64,
    pub core: f64,
    pub gpu: Option<f64>,
    pub ram: f64,
}

/// "gpu", "cpu", "ram" or "none" (nothing is full: an FPS limit, VSync or the game itself).
pub fn verdict(l: &Load) -> &'static str {
    if l.ram >= 94.0 {
        "ram"
    } else if l.gpu.is_some_and(|g| g >= 90.0) {
        "gpu"
    } else if l.cpu >= 85.0 || l.core >= 88.0 {
        "cpu"
    } else if l.gpu.is_none() {
        "unknown"
    } else {
        "none"
    }
}

/// Usage of each core between two readings, in percent.
fn busy(before: &[(u64, u64)], after: &[(u64, u64)]) -> Vec<f64> {
    before
        .iter()
        .zip(after)
        .filter_map(|((idle0, total0), (idle1, total1))| {
            let total = total1.checked_sub(*total0).filter(|t| *t > 0)? as f64;
            Some((100.0 * (1.0 - idle1.saturating_sub(*idle0) as f64 / total)).clamp(0.0, 100.0))
        })
        .collect()
}

/// Watches in the background until `finish` is called.
pub struct Watch {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<Load>>,
}

impl Watch {
    pub fn start() -> Watch {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            let gpu = native::GpuCounter::open();
            let mut last = native::core_times();
            let (mut n, mut sum, mut cards) = (0.0, Load::default(), (0.0, 0.0));
            while !flag.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1000));
                let now = native::core_times();
                let cores = busy(&last, &now);
                last = now;
                if cores.is_empty() {
                    continue;
                }
                n += 1.0;
                sum.cpu += cores.iter().sum::<f64>() / cores.len() as f64;
                sum.core += cores.iter().copied().fold(0.0, f64::max);
                let (total, free) = native::memory();
                sum.ram += if total > 0 { 100.0 * (1.0 - free as f64 / total as f64) } else { 0.0 };
                if let Some(v) = gpu.as_ref().and_then(|g| g.sample()) {
                    cards = (cards.0 + v, cards.1 + 1.0);
                }
            }
            if n == 0.0 {
                return Load::default();
            }
            Load { cpu: sum.cpu / n, core: sum.core / n, ram: sum.ram / n, gpu: (cards.1 > 0.0).then(|| cards.0 / cards.1) }
        });
        Watch { stop, thread: Some(thread) }
    }

    /// Averages and the verdict.
    pub fn finish(mut self) -> Value {
        self.stop.store(true, Ordering::SeqCst);
        let load = self.thread.take().and_then(|t| t.join().ok()).unwrap_or_default();
        json!({ "kind": verdict(&load), "cpu": load.cpu, "core": load.core, "gpu": load.gpu, "ram": load.ram })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        let l = |cpu, core, gpu, ram| Load { cpu, core, gpu: Some(gpu), ram };
        assert_eq!(verdict(&l(40.0, 70.0, 98.0, 60.0)), "gpu");
        assert_eq!(verdict(&l(60.0, 95.0, 55.0, 60.0)), "cpu");
        assert_eq!(verdict(&l(60.0, 95.0, 55.0, 97.0)), "ram");
        assert_eq!(verdict(&l(30.0, 40.0, 50.0, 60.0)), "none");
        assert_eq!(verdict(&Load { cpu: 10.0, core: 20.0, gpu: None, ram: 20.0 }), "unknown");
    }

    #[test]
    fn core_usage() {
        assert_eq!(busy(&[(0, 0), (0, 0)], &[(50, 100), (100, 100)]), vec![50.0, 0.0]);
        assert!(busy(&[(0, 5)], &[(0, 5)]).is_empty());
        assert_eq!(native::core_times().len(), std::thread::available_parallelism().unwrap().get());
    }
}
