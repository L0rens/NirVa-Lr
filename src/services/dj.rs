use super::{Event, Tx};
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub id: u32,
    pub name: String,
    levels: Vec<u32>,
}
fn parse(data: &[u8]) -> Option<Vec<Stream>> {
    let json: serde_json::Value = serde_json::from_slice(data).ok()?;
    Some(
        json.as_array()?
            .iter()
            .filter_map(|s| {
                let id = s["index"].as_u64()?.try_into().ok()?;
                let props = &s["properties"];
                let name = props["application.name"]
                    .as_str()
                    .or_else(|| props["media.name"].as_str())?
                    .to_owned();
                let channels = s["channel_map"].as_str()?;
                let levels = channels
                    .split(',')
                    .map(|key| s["volume"][key.trim()]["value"].as_u64()?.try_into().ok())
                    .collect::<Option<Vec<u32>>>()?;
                Some(Stream { id, name, levels })
            })
            .collect(),
    )
}
fn list() -> Option<Vec<Stream>> {
    let out = crate::dev::device_command("pactl")
        .args(["-f", "json", "list", "sink-inputs"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse(&out.stdout)
}
fn gain(side: usize, pos: u8) -> u32 {
    let x = u32::from(pos.min(100));
    if side == 0 {
        100 - x.saturating_sub(50) * 2
    } else {
        (x * 2).min(100)
    }
}
fn levels(s: &Stream, side: usize, pos: u8) -> Vec<u32> {
    s.levels
        .iter()
        .map(|v| ((*v as u64 * gain(side, pos) as u64 + 50) / 100) as u32)
        .collect()
}
fn set(id: u32, values: &[u32]) -> bool {
    crate::dev::device_command("pactl")
        .arg("set-sink-input-volume")
        .arg(id.to_string())
        .args(values.iter().map(u32::to_string))
        .output()
        .is_ok_and(|o| o.status.success())
}
pub enum Request {
    Scan,
    Fade([u32; 2], u8),
    Reset,
}
pub fn start(tx: Tx) -> Sender<Request> {
    let (send, recv) = mpsc::channel();
    std::thread::spawn(move || {
        let mut saved: Vec<(Stream, Vec<u32>)> = vec![];
        while let Ok(mut req) = recv.recv() {
            if crate::dev::isolated() {
                continue;
            }
            if matches!(req, Request::Fade(..)) {
                std::thread::sleep(Duration::from_millis(12));
                while let Ok(next) = recv.try_recv() {
                    if matches!(next, Request::Reset) {
                        req = next;
                        break;
                    }
                    if !matches!(next, Request::Scan) {
                        req = next
                    }
                }
            }
            let Some(mut live) = list() else {
                let _ = tx.send(Event::Decks(None));
                continue;
            };
            let mut reset = matches!(req, Request::Reset);
            for (s, last) in &saved {
                if !live
                    .iter()
                    .any(|t| t.id == s.id && t.name == s.name && t.levels == *last)
                {
                    reset = true
                }
            }
            if reset {
                for (s, last) in saved.drain(..) {
                    if let Some(t) = live
                        .iter_mut()
                        .find(|t| t.id == s.id && t.name == s.name && t.levels == last)
                        && set(s.id, &s.levels)
                    {
                        t.levels = s.levels
                    }
                }
                let _ = tx.send(Event::DjCenter);
            } else if let Request::Fade(ids, pos) = req {
                if saved.is_empty() {
                    saved = ids
                        .iter()
                        .filter_map(|id| {
                            live.iter()
                                .find(|t| t.id == *id)
                                .map(|t| (t.clone(), t.levels.clone()))
                        })
                        .collect();
                }
                if saved.len() == 2 && ids.iter().eq(saved.iter().map(|(s, _)| &s.id)) {
                    for (i, (s, last)) in saved.iter_mut().enumerate() {
                        let v = levels(s, i, pos);
                        if v != *last {
                            if set(s.id, &v) {
                                *last = v
                            } else {
                                let _ = tx.send(Event::Cmd(
                                    "osd Не удалось изменить громкость потока".into(),
                                ));
                            }
                        }
                    }
                    if pos == 50 && saved.iter().all(|(s, last)| s.levels == *last) {
                        saved.clear()
                    }
                } else {
                    saved.clear();
                    let _ = tx.send(Event::DjCenter);
                }
                continue;
            }
            if tx.send(Event::Decks(Some(live))).is_err() {
                break;
            }
        }
    });
    send
}
#[test]
fn stereo_fade() {
    let streams=parse(br#"[{"index":5,"properties":{"application.name":"Test"},"channel_map":"front-left,front-right","volume":{"front-right":{"value":32000},"front-left":{"value":64000}}}]"#).unwrap();
    let s = &streams[0];
    assert_eq!(levels(s, 0, 75), [32000, 16000]);
    assert_eq!(levels(s, 1, 0), [0, 0]);
    for i in 0..2 {
        assert_eq!(levels(s, i, 50), s.levels)
    }
}
