use super::{Event, Tx};
use crate::model::{Desktops, Stats};
use serde_json::Value;
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    process::Command,
    sync::mpsc,
    thread,
    time::Duration,
};

fn hypr(name: &str) -> Option<UnixStream> {
    let dir = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?)
        .join("hypr")
        .join(env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?);
    UnixStream::connect(dir.join(name)).ok()
}
fn query(request: &str) -> Option<Value> {
    let mut sock = hypr(".socket.sock")?;
    sock.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
    sock.write_all(request.as_bytes()).ok()?;
    let mut buf = Vec::new();
    sock.take(2_000_000).read_to_end(&mut buf).ok()?;
    serde_json::from_slice(&buf).ok()
}
pub fn dispatch(n: i64) -> Vec<String> {
    if n > 0
        && env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none()
        && env::var_os("SWAYSOCK").is_some()
    {
        return vec![
            "swaymsg".into(),
            "workspace".into(),
            "number".into(),
            n.to_string(),
        ];
    }
    let lua = lua();
    let arg = match (lua, n) {
        (true, 0) => "hl.dsp.exit()".into(),
        (true, _) => format!("hl.dsp.focus({{ workspace = {n} }})"),
        (false, 0) => "exit".into(),
        (false, _) => format!("workspace {n}"),
    };
    let mut cmd = vec!["hyprctl".into(), "dispatch".into()];
    if lua {
        cmd.push(arg)
    } else {
        cmd.extend(arg.split_whitespace().map(String::from))
    }
    cmd
}
fn desktops() -> Option<Desktops> {
    let mut d = Desktops::default();
    for m in query("j/monitors")?.as_array()? {
        let name = m["name"].as_str()?.to_owned();
        if m["focused"] == true {
            d.focused = name.clone()
        }
        d.active.insert(name, m["activeWorkspace"]["id"].as_i64()?);
    }
    for w in query("j/workspaces")?.as_array()? {
        if w["windows"].as_u64().unwrap_or_default() > 0 {
            d.used.insert(w["id"].as_i64()?);
        }
    }
    if let Some(dev) = query("j/devices")
        && let Some(k) = dev["keyboards"]
            .as_array()
            .and_then(|ks| ks.iter().find(|k| k["main"] == true))
    {
        let layout = k["active_keymap"].as_str().unwrap_or("");
        d.layout = if layout.starts_with("Russian") {
            "RU".into()
        } else if layout.starts_with("English") {
            "EN".into()
        } else {
            layout.chars().take(2).collect::<String>().to_uppercase()
        };
    }
    if let Some(v) = query("j/activewindow") {
        d.title = v["title"].as_str().unwrap_or_default().into();
    }
    Some(d)
}
fn focused(v: &Value) -> Option<&str> {
    if v["focused"] == true && matches!(v["type"].as_str(), Some("con" | "floating_con")) {
        return v["name"].as_str();
    }
    ["nodes", "floating_nodes"]
        .iter()
        .filter_map(|k| v[*k].as_array())
        .flatten()
        .find_map(focused)
}
fn watch(tx: Tx) {
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        if env::var_os("SWAYSOCK").is_some() {
            loop {
                if let Some(tree) = read("swaymsg", &["-r", "-t", "get_tree"])
                    .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                {
                    let mut d = Desktops {
                        title: focused(&tree).unwrap_or_default().into(),
                        ..Default::default()
                    };
                    if let Some(Value::Array(rows)) =
                        read("swaymsg", &["-r", "-t", "get_workspaces"])
                            .and_then(|s| serde_json::from_str(&s).ok())
                    {
                        for row in rows {
                            let Some(n) = row["num"].as_i64().filter(|v| *v > 0) else {
                                continue;
                            };
                            let output = row["output"].as_str().unwrap_or_default().to_owned();
                            if row["focused"] == true {
                                d.focused = output.clone();
                            }
                            if row["visible"] == true {
                                d.active.insert(output, n);
                            }
                            d.used.insert(n);
                        }
                    }
                    if tx.send(Event::Desktops(d)).is_err() {
                        break;
                    }
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
        return;
    }
    loop {
        if let Some(s) = hypr(".socket2.sock") {
            let refresh = || {
                if let Some(d) = desktops() {
                    let _ = tx.send(Event::Desktops(d));
                }
            };
            refresh();
            for line in BufReader::new(s).lines().map_while(Result::ok) {
                if matches!(
                    line.split(">>").next(),
                    Some(
                        "workspace"
                            | "workspacev2"
                            | "focusedmonv2"
                            | "focusedmon"
                            | "moveworkspace"
                            | "openwindow"
                            | "closewindow"
                            | "movewindow"
                            | "activewindow"
                            | "windowtitle"
                            | "activelayout"
                            | "monitoradded"
                            | "monitorremoved"
                            | "configreloaded"
                    )
                ) {
                    refresh()
                }
            }
        }
        thread::sleep(Duration::from_secs(2));
    }
}
fn read(cmd: &str, args: &[&str]) -> Option<String> {
    let out = super::media::command(cmd)
        .args(args)
        .env("LC_NUMERIC", "C")
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn stats() -> Stats {
    let disk = read("df", &["-P", "/"])
        .and_then(|v| {
            v.lines()
                .nth(1)?
                .split_whitespace()
                .nth(4)?
                .trim_end_matches('%')
                .parse()
                .ok()
        })
        .unwrap_or_default();
    let mut s = Stats {
        disk,
        ..Default::default()
    };
    if let Some(vol) = read("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]) {
        s.mute = vol.contains("MUTED");
        s.volume = vol
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<f32>().ok())
            .map(|v| (100. * v).round() as u16);
    }
    s.light = read("brightnessctl", &["-m"])
        .and_then(|v| v.split(',').nth(3)?.trim_end_matches('%').parse().ok());
    s.network = read(
        "nmcli",
        &["-t", "-f", "NAME,TYPE", "connection", "show", "--active"],
    )
    .and_then(|lines| {
        lines
            .lines()
            .filter_map(|s| s.rsplit_once(':'))
            .find(|(_, t)| *t != "loopback")
            .map(|(n, _)| n.to_owned())
    })
    .unwrap_or_default();
    if s.network.is_empty()
        && let Ok(devices) = fs::read_dir("/sys/class/net")
    {
        s.network = devices
            .flatten()
            .find(|p| {
                p.file_name() != "lo"
                    && fs::read_to_string(p.path().join("operstate"))
                        .is_ok_and(|s| s.trim() == "up")
            })
            .map(|p| p.file_name().to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    s.music = read(
        "playerctl",
        &["metadata", "--format", "{{artist}}  ·  {{title}}"],
    )
    .unwrap_or_default();
    if let Ok(items) = fs::read_dir("/sys/class/power_supply") {
        for p in items.flatten().map(|d| d.path()) {
            if fs::read_to_string(p.join("type")).is_ok_and(|v| v.trim() == "Battery") {
                s.battery = fs::read_to_string(p.join("capacity"))
                    .ok()
                    .and_then(|v| v.trim().parse().ok());
                s.charging =
                    fs::read_to_string(p.join("status")).is_ok_and(|v| v.trim() == "Charging");
                break;
            }
        }
    }
    if let Ok(info) = fs::read_to_string("/proc/meminfo") {
        let kb = |key: &str| {
            info.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
                .unwrap_or_default()
        };
        s.memory = kb("MemTotal:").saturating_sub(kb("MemAvailable:")) / 1024;
    }
    s
}
fn adjust(key: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match key {
        "louder" => (
            "wpctl",
            &["set-volume", "-l", "1", "@DEFAULT_AUDIO_SINK@", "5%+"],
        ),
        "quieter" => ("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]),
        "mute" => ("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]),
        "mic" => ("wpctl", &["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]),
        "brighter" => ("brightnessctl", &["-n", "2", "set", "5%+"]),
        "dimmer" => ("brightnessctl", &["-n", "2", "set", "5%-"]),
        "play" => ("playerctl", &["play-pause"]),
        "prev" => ("playerctl", &["previous"]),
        "next" => ("playerctl", &["next"]),
        _ => return None,
    })
}
pub fn start(tx: Tx) -> mpsc::Sender<String> {
    let d = tx.clone();
    thread::spawn(move || watch(d));
    let apps = tx.clone();
    thread::spawn(move || {
        super::apps::watch(apps);
    });
    let (send, recv) = mpsc::channel::<String>();
    thread::spawn(move || {
        let _ = tx.send(Event::Stats(stats()));
        let mut pending = None;
        let mut sliding = false;
        loop {
            let wait = if sliding {
                Duration::from_millis(120)
            } else {
                Duration::from_secs(5)
            };
            match pending
                .take()
                .map(Ok)
                .unwrap_or_else(|| recv.recv_timeout(wait))
            {
                Ok(key) if crate::dev::isolated() && !playback(&key) => {
                    let _ = tx.send(Event::Cmd(
                        "osd Для устройств запусти nivra dev --devices".into(),
                    ));
                    continue;
                }
                Ok(mut key) => {
                    if key.starts_with("vol") {
                        while let Ok(next) = recv.try_recv() {
                            if !next.starts_with("vol") {
                                pending = Some(next);
                                break;
                            }
                            key = next;
                        }
                    }
                    let result = if let Some(v) =
                        key.strip_prefix("vol").and_then(|v| v.parse::<u8>().ok())
                    {
                        Some((
                            "wpctl",
                            read(
                                "wpctl",
                                &[
                                    "set-volume",
                                    "@DEFAULT_AUDIO_SINK@",
                                    &format!("{}%", v.min(100)),
                                ],
                            )
                            .is_some(),
                        ))
                    } else if let Some(v) =
                        key.strip_prefix("lux").and_then(|v| v.parse::<u8>().ok())
                    {
                        Some((
                            "brightnessctl",
                            read("brightnessctl", &["set", &format!("{}%", v.clamp(2, 100))])
                                .is_some(),
                        ))
                    } else {
                        adjust(&key).map(|(cmd, args)| (cmd, read(cmd, args).is_some()))
                    };
                    if let Some((cmd, ok)) = result {
                        if ok && key.starts_with("vol") {
                            sliding = true;
                            thread::sleep(Duration::from_millis(12));
                            continue;
                        }
                        let key = if key.starts_with("vol") {
                            "louder"
                        } else if key.starts_with("lux") {
                            "brighter"
                        } else {
                            &key
                        };
                        let _ = tx.send(Event::Stats(stats()));
                        let _ = tx.send(Event::Cmd(if ok {
                            format!("level {key}")
                        } else {
                            format!("osd Недоступно: {cmd}")
                        }));
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    sliding = false;
                    if tx.send(Event::Stats(stats())).is_err() {
                        break;
                    }
                }
            }
        }
    });
    send
}
fn lua() -> bool {
    if crate::dev::active() {
        return env::var_os("NIVRA_LUA").is_some_and(|s| s == "1");
    }
    crate::config::base().is_ok_and(|base| base.join("hypr/hyprland.lua").is_file())
}
pub fn windows() -> Vec<super::apps::App> {
    let Some(Value::Array(mut clients)) = query("j/clients") else {
        return vec![];
    };
    clients.sort_by_key(|v| v["focusHistoryID"].as_u64().unwrap_or(u64::MAX));
    clients
        .into_iter()
        .filter_map(|v| {
            if v["mapped"] != true {
                return None;
            }
            let address = v["address"].as_str()?;
            u64::from_str_radix(address.strip_prefix("0x")?, 16).ok()?;
            let mut argv = vec!["hyprctl".into(), "dispatch".into()];
            if lua() {
                argv.push(format!(
                    "hl.dsp.focus({{ window = \"address:{address}\" }})"
                ))
            } else {
                argv.extend(["focuswindow".into(), format!("address:{address}")])
            }
            let name = format!(
                "{}  /  {}",
                v["class"].as_str()?,
                v["title"].as_str().unwrap_or_default()
            );
            Some(super::apps::App::new(&name, "", &argv))
        })
        .collect()
}
pub fn scratch() -> anyhow::Result<()> {
    let clients = query("j/clients").ok_or_else(|| anyhow::anyhow!("Нужен Hyprland"))?;
    let exists = clients
        .as_array()
        .is_some_and(|list| list.iter().any(|v| v["class"] == "nivra-drop"));
    if !exists {
        let mut child = crate::terminal::command(true)?.spawn()?;
        for _ in 0..50 {
            if child.try_wait()?.is_some() {
                anyhow::bail!("Kitty завершился")
            }
            thread::sleep(Duration::from_millis(40));
            if query("j/clients").is_some_and(|v| {
                v.as_array()
                    .is_some_and(|a| a.iter().any(|c| c["class"] == "nivra-drop"))
            }) {
                break;
            }
        }
    }
    let mut cmd = Command::new("hyprctl");
    cmd.arg("dispatch");
    if lua() {
        cmd.arg("hl.dsp.workspace.toggle_special(\"nivra\")");
    } else {
        cmd.args(["togglespecialworkspace", "nivra"]);
    }
    anyhow::ensure!(cmd.status()?.success(), "Не удалось переключить терминал");
    Ok(())
}

#[test]
fn focused_title_in_sway_tree() {
    let tree = serde_json::json!({"nodes":[{"nodes":[{"type":"con","name":"Other","focused":false}],"floating_nodes":[{"type":"floating_con","focused":true,"name":"Fish"}]}]});
    assert_eq!(focused(&tree), Some("Fish"));
}

fn playback(key: &str) -> bool {
    matches!(key, "play" | "prev" | "next")
}

#[test]
fn isolated_session_allows_only_local_playback() {
    for k in ["play", "prev", "next"] {
        assert!(playback(k));
        assert_eq!(adjust(k).unwrap().0, "playerctl");
    }
    for k in [
        "vol90", "lux40", "mute", "mic", "brighter", "louder", "poweroff",
    ] {
        assert!(!playback(k));
    }
}
