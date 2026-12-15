#![forbid(unsafe_code)]
//! SigmaOS-hrtimer — high-resolution timer diagnostics.
//!
//! Reads clocksource sysfs, /proc/timer_list (when readable), and
//! hrtimer interrupt counters; reports timer health.

#[derive(Debug, Clone, Default)]
pub struct TimerStats {
    pub clocksource: Option<String>,
    pub available: Vec<String>,
    pub hrtimer_interrupts: u64,
    pub timer_list_entries: usize,
}

/// Current clocksource from sysfs.
pub fn current_clocksource(sys_root: &str) -> Option<String> {
    std::fs::read_to_string(format!(
        "{sys_root}/devices/system/clocksource/clocksource0/current_clocksource"
    ))
    .ok()
    .map(|s| s.trim().to_string())
}

/// Available clocksources.
pub fn available_clocksources(sys_root: &str) -> Vec<String> {
    let dir = format!("{sys_root}/devices/system/clocksource");
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("clocksource") && n != "clocksource0" {
                out.push(n);
            }
        }
    }
    out.sort();
    out
}

/// Parse /proc/timer_list for hrtimer entries (needs root usually).
pub fn parse_timer_list(text: &str) -> usize {
    text.lines().filter(|l| l.contains("hrtimer")).count()
}

/// hrtimer interrupt count from /proc/interrupts.
pub fn hrtimer_interrupts(proc_interrupts: &str) -> u64 {
    proc_interrupts
        .lines()
        .filter(|l| l.to_lowercase().contains("hrtimer"))
        .map(|l| {
            l.split_whitespace()
                .filter_map(|t| t.parse::<u64>().ok())
                .sum::<u64>()
        })
        .sum()
}

/// Collect stats from live system.
pub fn collect(sys_root: &str, proc_root: &str) -> TimerStats {
    let timer_list_entries = std::fs::read_to_string(format!("{proc_root}/timer_list"))
        .map(|t| parse_timer_list(&t))
        .unwrap_or_default();
    let hrtimer_interrupts = std::fs::read_to_string(format!("{proc_root}/interrupts"))
        .map(|t| hrtimer_interrupts(&t))
        .unwrap_or_default();
    TimerStats {
        clocksource: current_clocksource(sys_root),
        available: available_clocksources(sys_root),
        hrtimer_interrupts,
        timer_list_entries,
    }
}

/// Health verdict.
pub fn verdict(s: &TimerStats) -> &'static str {
    match &s.clocksource {
        Some(cs) if cs.contains("tsc") || cs.contains("acpi_pm") || cs.contains("hpet") => "ok",
        Some(_) => "degraded",
        None => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_timer_list_counts_hrtimer() {
        let t = "Timer List Version: v0.9\nCPU: 0\n  hrtimer: active\n  hrtimer: pending\n";
        assert_eq!(parse_timer_list(t), 2);
    }

    #[test]
    fn interrupts_sum() {
        let t = "  0:  123  0  0  hrtimer\n  1:  5  6  7  PCI-MSI hrtimer\n";
        assert_eq!(hrtimer_interrupts(t), 141);
    }

    #[test]
    fn verdict_values() {
        assert_eq!(
            verdict(&TimerStats {
                clocksource: Some("tsc".into()),
                ..Default::default()
            }),
            "ok"
        );
        assert_eq!(
            verdict(&TimerStats {
                clocksource: None,
                ..Default::default()
            }),
            "unknown"
        );
    }
}
