use super::{Event, Tx};
use std::{
    fs, thread,
    time::{Duration, Instant},
};

#[derive(Default, Debug, Clone, Copy)]
pub struct Sample {
    pub cpu: f32,
    pub ram: f32,
    pub temp: Option<f32>,
    pub rx: f32,
    pub tx: f32,
    pub uptime: u64,
}
fn cpu() -> (u64, u64) {
    let s = fs::read_to_string("/proc/stat").unwrap_or_default();
    let mut total = 0;
    let mut idle = 0;
    for (i, n) in s.split_whitespace().skip(1).take(8).enumerate() {
        let n = n.parse::<u64>().unwrap_or_default();
        total += n;
        if i == 3 || i == 4 {
            idle += n
        }
    }
    (total, idle)
}
fn net() -> (u64, u64) {
    let mut result = (0, 0);
    for line in fs::read_to_string("/proc/net/dev")
        .unwrap_or_default()
        .lines()
        .skip(2)
    {
        if let Some((device, values)) = line.split_once(':')
            && device.trim() != "lo"
        {
            let mut fields = values.split_whitespace();
            result.0 += fields
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or_default();
            result.1 += fields
                .nth(7)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or_default();
        }
    }
    result
}
fn ram() -> f32 {
    let s = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb = |key: &str| {
        s.lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| line.split_whitespace().nth(1)?.parse::<f32>().ok())
            .unwrap_or(0.)
    };
    100. * (1. - kb("MemAvailable:") / kb("MemTotal:").max(1.))
}
fn temp() -> Option<f32> {
    for (prefix, field, name) in [
        ("/sys/class/hwmon", "temp1_input", "name"),
        ("/sys/class/thermal", "temp", "type"),
    ] {
        for dev in fs::read_dir(prefix).into_iter().flatten().flatten() {
            let Ok(label) = fs::read_to_string(dev.path().join(name)) else {
                continue;
            };
            if [
                "k10temp",
                "coretemp",
                "x86_pkg_temp",
                "cpu-thermal",
                "zenpower",
                "cpu_thermal",
            ]
            .contains(&label.trim())
                && let Ok(raw) = fs::read_to_string(dev.path().join(field))
                && let Ok(v) = raw.trim().parse::<f32>()
            {
                return Some(v / 1000.);
            }
        }
    }
    None
}
pub fn start(tx: Tx) {
    thread::spawn(move || {
        let mut last = (cpu(), net(), Instant::now());
        loop {
            thread::sleep(Duration::from_secs(1));
            let (now, traffic) = (cpu(), net());
            let divisor = last.2.elapsed().as_secs_f32() * 1024.;
            let idle = now.1.saturating_sub(last.0.1) as f32;
            let total = now.0.saturating_sub(last.0.0).max(1) as f32;
            let uptime = fs::read_to_string("/proc/uptime")
                .ok()
                .and_then(|s| s.split('.').next()?.parse().ok())
                .unwrap_or(0);
            let s = Sample {
                cpu: 100. * (1. - idle / total).clamp(0., 1.),
                ram: ram(),
                temp: temp(),
                uptime,
                rx: traffic.0.saturating_sub(last.1.0) as f32 / divisor,
                tx: traffic.1.saturating_sub(last.1.1) as f32 / divisor,
            };
            last = (now, traffic, Instant::now());
            if tx.send(Event::Sample(s)).is_err() {
                break;
            }
        }
    });
}
