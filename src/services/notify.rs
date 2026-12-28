use super::{Event, Tx};
use crate::model::Notice;
use std::{
    collections::HashMap,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use zbus::{blocking::connection::Builder, interface, zvariant::OwnedValue};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
struct Server {
    tx: Tx,
    last: u32,
}
#[interface(name = "org.freedesktop.Notifications")]
impl Server {
    fn get_capabilities(&self) -> Vec<&str> {
        vec!["body"]
    }
    fn get_server_information(&self) -> (String, String, String, String) {
        (
            "Nivra".into(),
            "Nivra".into(),
            env!("CARGO_PKG_VERSION").into(),
            "1.2".into(),
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &mut self,
        app_name: String,
        replaces_id: u32,
        _app_icon: String,
        summary: String,
        body: String,
        _actions: Vec<String>,
        _hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let id = if replaces_id > 0 && replaces_id <= self.last {
            replaces_id
        } else {
            self.last = self.last.wrapping_add(1).max(1);
            self.last
        };
        let ms = if expire_timeout < 0 {
            5500
        } else {
            expire_timeout as u64
        };
        let clean = |s: String| {
            s.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(500)
                .collect()
        };
        let _ = self.tx.send(Event::Notice(Notice {
            id,
            app: clean(app_name),
            title: clean(summary),
            body: clean(body),
            expires: (ms != 0).then(|| Instant::now() + Duration::from_millis(ms)),
        }));
        id
    }
    fn close_notification(&self, id: u32) {
        let _ = self.tx.send(Event::Close(id));
    }
}
pub fn start(tx: Tx) -> mpsc::Sender<(u32, u32)> {
    let (send, recv) = mpsc::channel::<(u32, u32)>();
    thread::spawn(move || {
        let result = Builder::session()
            .and_then(|b| b.name(NAME))
            .and_then(|b| b.serve_at(PATH, Server { tx, last: 0 }))
            .and_then(|b| b.build());
        match result {
            Ok(conn) => {
                for pair in recv {
                    let _ = conn.emit_signal(None::<&str>, PATH, NAME, "NotificationClosed", &pair);
                }
            }
            Err(e) => eprintln!("Nivra: уведомления недоступны: {e}"),
        }
    });
    send
}
