#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-hrtimer — timer diagnostics CLI.
//!
//! Usage: sigmaos-hrtimer [status]
//! Env SIGMAOS_SYSFS, SIGMAOS_PROC override roots.

use hrtimer as lib;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] != "status" {
        eprintln!("usage: sigmaos-hrtimer [status]");
        return ExitCode::from(2);
    }
    let sys = std::env::var("SIGMAOS_SYSFS").unwrap_or_else(|_| "/sys".into());
    let proc = std::env::var("SIGMAOS_PROC").unwrap_or_else(|_| "/proc".into());
    let s = lib::collect(&sys, &proc);
    println!("clocksource: {}", s.clocksource.as_deref().unwrap_or("-"));
    println!(
        "available: {}",
        if s.available.is_empty() {
            "-".into()
        } else {
            s.available.join(", ")
        }
    );
    println!("hrtimer interrupts: {}", s.hrtimer_interrupts);
    println!("timer_list hrtimer entries: {}", s.timer_list_entries);
    println!("verdict: {}", lib::verdict(&s));
    ExitCode::SUCCESS
}
