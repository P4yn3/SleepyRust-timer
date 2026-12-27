//! Timer state machine, independent of the UI and the Windows API.
//! Platform actions (screen off, shutdown, idle time, closing programs) go through `Platform`,
//! so the logic can be tested with a fake platform.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::win::{self, CloseTarget};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Shutdown,
    Sleep,
    Screen,
}

impl Action {
    pub fn key(self) -> &'static str {
        match self {
            Action::Shutdown => "shutdown",
            Action::Sleep => "sleep",
            Action::Screen => "screen",
        }
    }
    pub fn from_key(s: &str) -> Action {
        match s {
            "sleep" => Action::Sleep,
            "screen" => Action::Screen,
            _ => Action::Shutdown,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Timer1,
    Closing,
    Timer2,
}

/// Platform actions needed by the timer. `WinPlatform` is the real implementation.
pub trait Platform {
    fn monitor_off(&mut self);
    fn shutdown(&mut self);
    fn idle_millis(&mut self) -> u128;
    fn find_targets(&mut self, entries: &[(String, bool)]) -> Vec<CloseTarget>;
    /// Starts closing the targets in the background and returns a channel that signals completion.
    fn start_close(&mut self, targets: Vec<CloseTarget>, cancel: Arc<AtomicBool>) -> mpsc::Receiver<()>;
}

/// Real platform: calls the Windows helpers in `win`.
pub struct WinPlatform;

impl Platform for WinPlatform {
    fn monitor_off(&mut self) {
        win::monitor_off();
    }
    fn shutdown(&mut self) {
        win::shutdown_pc();
    }
    fn idle_millis(&mut self) -> u128 {
        win::idle_millis() as u128
    }
    fn find_targets(&mut self, entries: &[(String, bool)]) -> Vec<CloseTarget> {
        win::find_targets(entries)
    }
    fn start_close(&mut self, targets: Vec<CloseTarget>, cancel: Arc<AtomicBool>) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            win::close_programs_blocking(targets, &cancel);
            let _ = tx.send(());
        });
        rx
    }
}

pub fn dur_from(min: u32, sec: u32) -> Duration {
    Duration::from_secs(min as u64 * 60 + sec as u64)
}

pub fn fmt_mmss(total_secs: u64) -> String {
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
}

pub fn fmt_remaining(d: Duration) -> String {
    fmt_mmss(d.as_secs_f64().ceil() as u64)
}

fn frac(total: Duration, rem: Duration) -> f32 {
    let elapsed = total.saturating_sub(rem).as_secs_f32();
    (elapsed / total.as_secs_f32().max(0.001)).clamp(0.0, 1.0)
}

/// One running countdown / sleep sequence.
pub struct Run {
    pub action: Action,
    pub phase: Phase,
    pub t1_total: Duration,
    pub t1_deadline: Instant,
    pub t2_total: Duration,
    pub t2_deadline: Option<Instant>,
    pub reoff_interval: Option<Duration>,
    pub screen_off: bool,
    pub last_off: Option<Instant>,
    pub reoff_after_wake: Option<Duration>,
    pub next_poll: Instant,
    pause_started: Option<Instant>,
    kill_rx: Option<mpsc::Receiver<()>>,
    kill_cancel: Arc<AtomicBool>,
}

impl Run {
    /// Creates a run that starts in Timer 1 at `now`.
    pub fn new(action: Action, now: Instant, t1: Duration, t2: Duration, reoff: Option<Duration>) -> Self {
        Self {
            action,
            phase: Phase::Timer1,
            t1_total: t1,
            t1_deadline: now + t1,
            t2_total: t2,
            t2_deadline: None,
            reoff_interval: reoff,
            screen_off: false,
            last_off: None,
            reoff_after_wake: None,
            next_poll: now,
            pause_started: None,
            kill_rx: None,
            kill_cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Aborts a running close job (used when the run is cancelled or ends).
    pub fn cancel(&self) {
        self.kill_cancel.store(true, Ordering::Relaxed);
    }

    /// Remaining time in the current phase and progress fraction (0..1).
    pub fn progress(&self, now: Instant) -> (Duration, f32) {
        match self.phase {
            Phase::Timer1 => {
                let rem = self.t1_deadline.saturating_duration_since(now);
                (rem, frac(self.t1_total, rem))
            }
            Phase::Closing => (Duration::ZERO, 1.0),
            Phase::Timer2 => {
                let rem = self.t2_deadline.map(|d| d.saturating_duration_since(now)).unwrap_or_default();
                (rem, frac(self.t2_total, rem))
            }
        }
    }

    fn enter_timer2(&mut self, now: Instant) {
        self.phase = Phase::Timer2;
        // Timer 2 keeps its end time when it was already started before a Timer 1 restart.
        if self.t2_deadline.is_none() {
            self.t2_deadline = Some(now + self.t2_total);
        }
        self.screen_off = true;
        self.last_off = Some(now);
        self.reoff_after_wake = None;
        self.kill_rx = None;
        self.next_poll = now + Duration::from_millis(500);
    }

    /// Restarts Timer 1: it counts down from its full duration again and then closes
    /// the programs and turns the screen off again. Timer 2 is not changed; a running
    /// Timer 2 keeps its end time.
    pub fn restart_t1(&mut self, now: Instant) {
        // Stop a running close job. Programs that are already closed stay closed.
        self.kill_cancel.store(true, Ordering::Relaxed);
        self.kill_cancel = Arc::new(AtomicBool::new(false));
        self.kill_rx = None;
        self.phase = Phase::Timer1;
        self.t1_deadline = now + self.t1_total;
        // The user is at the PC, so the screen is on. No screen-off-again while Timer 1 runs.
        self.screen_off = false;
        self.last_off = None;
        self.reoff_after_wake = None;
        self.next_poll = now;
    }

    /// Advances the state machine to `now`.
    /// While `paused` is true (cancel confirmation is shown), the deadlines do not advance.
    /// `entries` are the enabled programs as (exe file name, kill_now) for the Sleep and Screen actions.
    /// Returns true when the run has ended; a shutdown has then already been requested.
    pub fn tick(&mut self, now: Instant, paused: bool, entries: &[(String, bool)], p: &mut dyn Platform) -> bool {
        match (paused, self.pause_started) {
            (true, None) => self.pause_started = Some(now),
            (false, Some(t0)) => {
                let d = now.saturating_duration_since(t0);
                self.t1_deadline += d;
                if let Some(dl) = self.t2_deadline.as_mut() {
                    *dl += d;
                }
                if let Some(lo) = self.last_off.as_mut() {
                    *lo += d;
                }
                self.next_poll += d;
                self.pause_started = None;
            }
            _ => {}
        }
        if self.pause_started.is_some() {
            return false;
        }
        // Timer 2 has a fixed end time. Restarting Timer 1 does not change it.
        if let Some(dl) = self.t2_deadline {
            if now >= dl {
                if self.action == Action::Sleep {
                    p.shutdown();
                }
                return true;
            }
        }
        let mut finished = false;
        let mut shutdown = false;
        match self.phase {
            Phase::Timer1 => {
                if now >= self.t1_deadline {
                    match self.action {
                        Action::Shutdown => {
                            finished = true;
                            shutdown = true;
                        }
                        Action::Sleep | Action::Screen => {
                            let targets = p.find_targets(entries);
                            if targets.is_empty() {
                                p.monitor_off();
                                if self.action == Action::Screen {
                                    finished = true;
                                } else {
                                    self.enter_timer2(now);
                                }
                            } else {
                                self.kill_rx = Some(p.start_close(targets, self.kill_cancel.clone()));
                                self.phase = Phase::Closing;
                            }
                        }
                    }
                }
            }
            Phase::Closing => {
                let done = match &self.kill_rx {
                    Some(rx) => rx.try_recv().is_ok(),
                    None => true,
                };
                if done {
                    self.kill_rx = None;
                    p.monitor_off();
                    if self.action == Action::Screen {
                        finished = true;
                    } else {
                        self.enter_timer2(now);
                    }
                }
            }
            Phase::Timer2 => {
                if now >= self.next_poll {
                    self.next_poll = now + Duration::from_millis(500);
                    let idle = p.idle_millis();
                    if self.screen_off {
                        // After "screen off" wait for new input: idle falls below about 1.5 s
                        // and the last input happened after the screen was turned off.
                        if let Some(off_at) = self.last_off {
                            let since_off = now.saturating_duration_since(off_at).as_millis();
                            if since_off >= 250 && idle < 1500 && idle < since_off {
                                self.screen_off = false;
                                let remaining =
                                    self.t2_deadline.map(|d| d.saturating_duration_since(now)).unwrap_or_default();
                                // No further screen-off if the interval is longer than the remaining Timer 2 time.
                                self.reoff_after_wake = match self.reoff_interval {
                                    Some(iv) if iv <= remaining => Some(iv),
                                    _ => None,
                                };
                            }
                        }
                    } else if let Some(iv) = self.reoff_after_wake {
                        // Screen is on: turn it off again when the idle time reaches the chosen interval.
                        if idle >= iv.as_millis() {
                            p.monitor_off();
                            self.screen_off = true;
                            self.last_off = Some(now);
                            self.reoff_after_wake = None;
                            self.next_poll = now + Duration::from_millis(500);
                        }
                    }
                }
            }
        }
        if shutdown {
            p.shutdown();
        }
        finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        monitor_offs: usize,
        shutdowns: usize,
        idle: u128,
        targets: Vec<CloseTarget>,
        done_tx: Option<mpsc::Sender<()>>,
        cancel_flag: Option<Arc<AtomicBool>>,
        close_started: usize,
    }

    impl Fake {
        fn new() -> Self {
            Self {
                monitor_offs: 0,
                shutdowns: 0,
                idle: 100_000,
                targets: Vec::new(),
                done_tx: None,
                cancel_flag: None,
                close_started: 0,
            }
        }
    }

    impl Platform for Fake {
        fn monitor_off(&mut self) {
            self.monitor_offs += 1;
        }
        fn shutdown(&mut self) {
            self.shutdowns += 1;
        }
        fn idle_millis(&mut self) -> u128 {
            self.idle
        }
        fn find_targets(&mut self, _entries: &[(String, bool)]) -> Vec<CloseTarget> {
            self.targets.clone()
        }
        fn start_close(&mut self, _targets: Vec<CloseTarget>, cancel: Arc<AtomicBool>) -> mpsc::Receiver<()> {
            let (tx, rx) = mpsc::channel();
            self.done_tx = Some(tx);
            self.cancel_flag = Some(cancel);
            self.close_started += 1;
            rx
        }
    }

    #[test]
    fn format_times() {
        assert_eq!(fmt_mmss(0), "00:00");
        assert_eq!(fmt_mmss(65), "01:05");
        assert_eq!(fmt_remaining(Duration::from_millis(1500)), "00:02");
        assert_eq!(dur_from(2, 30), Duration::from_secs(150));
    }

    #[test]
    fn shutdown_counts_down_then_shuts_down() {
        let base = Instant::now();
        let mut run = Run::new(Action::Shutdown, base, Duration::from_secs(60), Duration::ZERO, None);
        let mut plat = Fake::new();
        assert!(!run.tick(base + Duration::from_secs(59), false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 0);
        assert_eq!(plat.monitor_offs, 0);
        let (rem, frac) = run.progress(base + Duration::from_secs(10));
        assert_eq!(fmt_remaining(rem), "00:50");
        assert!((frac - 10.0 / 60.0).abs() < 0.001);
        assert!(run.tick(base + Duration::from_secs(60), false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn screen_mode_closes_programs_turns_off_screen_and_ends_without_shutdown() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let mut run = Run::new(Action::Screen, base, t1, Duration::ZERO, None);
        let mut plat = Fake::new();
        plat.targets = vec![CloseTarget { pid: 42, kill_now: false }];
        let entries = vec![("notepad.exe".to_string(), false)];
        let t = base + t1;
        assert!(!run.tick(t, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        assert_eq!(plat.close_started, 1);
        assert_eq!(plat.monitor_offs, 0);
        // The close job is still running; the screen stays on.
        assert!(!run.tick(t + Duration::from_millis(250), false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        assert_eq!(plat.monitor_offs, 0);
        // Close job done: the screen turns off and the run ends. No Timer 2, no shutdown.
        plat.done_tx.as_ref().unwrap().send(()).unwrap();
        let t_end = t + Duration::from_millis(500);
        assert!(run.tick(t_end, false, &entries, &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(plat.shutdowns, 0);
        assert!(run.t2_deadline.is_none());
        assert!(!plat.cancel_flag.as_ref().unwrap().load(Ordering::Relaxed));
    }

    #[test]
    fn screen_mode_without_targets_turns_off_screen_and_ends() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let mut run = Run::new(Action::Screen, base, t1, Duration::ZERO, None);
        let mut plat = Fake::new();
        let entries = vec![("notepad.exe".to_string(), false)];
        assert!(!run.tick(base + t1 - Duration::from_millis(1), false, &entries, &mut plat));
        assert_eq!(plat.monitor_offs, 0);
        assert!(run.tick(base + t1, false, &entries, &mut plat));
        assert_eq!(plat.close_started, 0);
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(plat.shutdowns, 0);
        assert!(run.t2_deadline.is_none());
    }

    #[test]
    fn sleep_wakes_and_reoffs_screen_during_timer2() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let t2 = Duration::from_secs(120);
        let mut run = Run::new(Action::Sleep, base, t1, t2, Some(Duration::from_secs(60)));
        let mut plat = Fake::new();
        let t = base + t1;
        assert!(!run.tick(t, false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(run.phase, Phase::Timer2);
        assert!(run.screen_off);
        // One second later there is no new input (idle is still large).
        assert!(!run.tick(t + Duration::from_secs(1), false, &[], &mut plat));
        assert!(run.screen_off);
        assert_eq!(plat.monitor_offs, 1);
        // New input: idle is small, so the screen is treated as woken.
        plat.idle = 200;
        let tw = t + Duration::from_secs(2);
        assert!(!run.tick(tw, false, &[], &mut plat));
        assert!(!run.screen_off);
        assert_eq!(run.reoff_after_wake, Some(Duration::from_secs(60)));
        // Idle time reaches the chosen interval: screen turns off again.
        plat.idle = 60_000;
        assert!(!run.tick(tw + Duration::from_secs(61), false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 2);
        assert!(run.screen_off);
        // Timer 2 ends: the PC shuts down.
        plat.idle = 100_000;
        assert!(run.tick(base + t1 + t2, false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn reoff_is_skipped_when_interval_exceeds_remaining_timer2() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let t2 = Duration::from_secs(100);
        let mut run = Run::new(Action::Sleep, base, t1, t2, Some(Duration::from_secs(120)));
        let mut plat = Fake::new();
        let t = base + t1;
        assert!(!run.tick(t, false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        // Wake-up 10 s before Timer 2 ends: only 10 s remain, interval is 120 s.
        plat.idle = 100;
        assert!(!run.tick(t + Duration::from_secs(90), false, &[], &mut plat));
        assert!(!run.screen_off);
        assert_eq!(run.reoff_after_wake, None);
        // Idle time grows, but the screen is not turned off again.
        plat.idle = 50_000;
        assert!(!run.tick(t + Duration::from_secs(95), false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert!(run.tick(t + t2, false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn sleep_closes_programs_then_turns_off_screen_then_shuts_down() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let t2 = Duration::from_secs(30);
        let mut run = Run::new(Action::Sleep, base, t1, t2, None);
        let mut plat = Fake::new();
        plat.targets = vec![CloseTarget { pid: 42, kill_now: false }];
        let entries = vec![("notepad.exe".to_string(), false)];
        let t = base + t1;
        assert!(!run.tick(t, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        assert_eq!(plat.close_started, 1);
        assert_eq!(plat.monitor_offs, 0);
        // The close job is still running.
        assert!(!run.tick(t + Duration::from_millis(250), false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        // Close job done: screen turns off and Timer 2 starts.
        plat.done_tx.as_ref().unwrap().send(()).unwrap();
        let t2_start = t + Duration::from_millis(500);
        assert!(!run.tick(t2_start, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Timer2);
        assert_eq!(plat.monitor_offs, 1);
        assert!(run.screen_off);
        assert!(!plat.cancel_flag.as_ref().unwrap().load(Ordering::Relaxed));
        // Cancel aborts the close job.
        run.cancel();
        assert!(plat.cancel_flag.as_ref().unwrap().load(Ordering::Relaxed));
        // Timer 2 ends: the PC shuts down.
        assert!(run.tick(t2_start + t2, false, &entries, &mut plat));
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn sleep_without_targets_skips_closing() {
        let base = Instant::now();
        let t1 = Duration::from_secs(5);
        let mut run = Run::new(Action::Sleep, base, t1, Duration::from_secs(60), None);
        let mut plat = Fake::new();
        let entries = vec![("notepad.exe".to_string(), false)];
        assert!(!run.tick(base + t1, false, &entries, &mut plat));
        assert_eq!(plat.close_started, 0);
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(run.phase, Phase::Timer2);
        assert!(run.screen_off);
    }

    #[test]
    fn pause_shifts_deadlines() {
        let base = Instant::now();
        let mut run = Run::new(Action::Shutdown, base, Duration::from_secs(60), Duration::ZERO, None);
        let mut plat = Fake::new();
        // Pause starts 50 s after the start and lasts 30 s.
        assert!(!run.tick(base + Duration::from_secs(50), true, &[], &mut plat));
        assert!(!run.tick(base + Duration::from_secs(80), false, &[], &mut plat));
        assert_eq!(run.t1_deadline, base + Duration::from_secs(90));
        assert_eq!(plat.shutdowns, 0);
        assert!(!run.tick(base + Duration::from_secs(89), false, &[], &mut plat));
        assert!(run.tick(base + Duration::from_secs(90), false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn restart_t1_during_timer1_resets_countdown() {
        let base = Instant::now();
        let t1 = Duration::from_secs(60);
        let t2 = Duration::from_secs(300);
        let mut run = Run::new(Action::Sleep, base, t1, t2, None);
        let mut plat = Fake::new();
        // 40 s into Timer 1: restart.
        let tr = base + Duration::from_secs(40);
        run.restart_t1(tr);
        assert_eq!(run.phase, Phase::Timer1);
        assert_eq!(run.t1_deadline, tr + t1);
        assert!(run.t2_deadline.is_none());
        // The old deadline passed, the new one is not reached yet.
        assert!(!run.tick(base + t1 + Duration::from_millis(1), false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 0);
        // The restarted Timer 1 runs its full duration, then Timer 2 starts as usual.
        assert!(!run.tick(tr + t1, false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(run.phase, Phase::Timer2);
        assert_eq!(run.t2_deadline, Some(tr + t1 + t2));
    }

    #[test]
    fn restart_t1_during_timer2_keeps_timer2_deadline() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let t2 = Duration::from_secs(100);
        let mut run = Run::new(Action::Sleep, base, t1, t2, Some(Duration::from_secs(120)));
        let mut plat = Fake::new();
        let t2_start = base + t1;
        assert!(!run.tick(t2_start, false, &[], &mut plat));
        assert_eq!(plat.monitor_offs, 1);
        assert_eq!(run.phase, Phase::Timer2);
        let t2_end = t2_start + t2;
        // Screen wakes and the user restarts Timer 1 at t2_start + 20 s.
        let tr = t2_start + Duration::from_secs(20);
        run.restart_t1(tr);
        assert_eq!(run.phase, Phase::Timer1);
        assert_eq!(run.t1_deadline, tr + t1);
        assert_eq!(run.t2_deadline, Some(t2_end));
        assert!(!run.screen_off);
        assert_eq!(run.reoff_after_wake, None);
        // Restarted Timer 1 ends: programs are closed and the screen turns off again.
        plat.targets = vec![CloseTarget { pid: 7, kill_now: false }];
        let entries = vec![("notepad.exe".to_string(), false)];
        let t1_end = tr + t1;
        assert!(!run.tick(t1_end, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        assert_eq!(plat.close_started, 1);
        plat.done_tx.as_ref().unwrap().send(()).unwrap();
        assert!(!run.tick(t1_end + Duration::from_millis(10), false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Timer2);
        assert_eq!(plat.monitor_offs, 2);
        assert!(run.screen_off);
        assert_eq!(run.t2_deadline, Some(t2_end));
        // Timer 2 still ends at its original time.
        assert!(!run.tick(t2_end - Duration::from_millis(1), false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 0);
        assert!(run.tick(t2_end, false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 1);
    }

    #[test]
    fn restart_t1_later_than_timer2_end_still_shuts_down_on_time() {
        let base = Instant::now();
        let t1 = Duration::from_secs(60);
        let t2 = Duration::from_secs(100);
        let mut run = Run::new(Action::Sleep, base, t1, t2, None);
        let mut plat = Fake::new();
        let t2_start = base + t1;
        assert!(!run.tick(t2_start, false, &[], &mut plat));
        let t2_end = t2_start + t2;
        // Restart shortly before Timer 2 ends: the restarted Timer 1 would end after Timer 2.
        let tr = t2_end - Duration::from_secs(5);
        run.restart_t1(tr);
        assert_eq!(run.phase, Phase::Timer1);
        assert!(run.t1_deadline > t2_end);
        assert!(!run.tick(t2_end - Duration::from_millis(1), false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 0);
        // Timer 2 is untouched: the PC shuts down at its end time, without a second screen-off.
        assert!(run.tick(t2_end, false, &[], &mut plat));
        assert_eq!(plat.shutdowns, 1);
        assert_eq!(plat.monitor_offs, 1);
    }

    #[test]
    fn restart_t1_during_closing_cancels_close_job() {
        let base = Instant::now();
        let t1 = Duration::from_secs(10);
        let mut run = Run::new(Action::Sleep, base, t1, Duration::from_secs(60), None);
        let mut plat = Fake::new();
        plat.targets = vec![CloseTarget { pid: 42, kill_now: false }];
        let entries = vec![("notepad.exe".to_string(), false)];
        let t = base + t1;
        assert!(!run.tick(t, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        let old_cancel = plat.cancel_flag.clone().unwrap();
        // Restart while the programs are being closed.
        let tr = t + Duration::from_millis(300);
        run.restart_t1(tr);
        assert!(old_cancel.load(Ordering::Relaxed));
        assert_eq!(run.phase, Phase::Timer1);
        assert_eq!(run.t1_deadline, tr + t1);
        assert!(run.kill_rx.is_none());
        // The old close job finishing does nothing (its channel is dropped); the screen stays on.
        assert!(plat.done_tx.as_ref().unwrap().send(()).is_err());
        assert!(!run.tick(t + Duration::from_millis(600), false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Timer1);
        assert_eq!(plat.monitor_offs, 0);
        assert!(run.t2_deadline.is_none());
        // The restarted Timer 1 closes the programs again when it ends.
        assert!(!run.tick(tr + t1 - Duration::from_millis(1), false, &entries, &mut plat));
        assert_eq!(plat.monitor_offs, 0);
        assert!(!run.tick(tr + t1, false, &entries, &mut plat));
        assert_eq!(run.phase, Phase::Closing);
        assert_eq!(plat.close_started, 2);
    }
}
