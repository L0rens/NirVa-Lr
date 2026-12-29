use super::{Event, Tx};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use tiny_skia::Pixmap;
use zbus::{
    blocking::{Connection, Proxy, connection::Builder},
    zvariant::{OwnedObjectPath, OwnedValue, Structure, Value},
};
const WATCH: &str = "org.kde.StatusNotifierWatcher";
const PATH: &str = "/StatusNotifierWatcher";
const SNI: &str = "org.kde.StatusNotifierItem";
type Registry = Arc<Mutex<Vec<String>>>;
struct Watcher(Registry);
#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    fn register_status_notifier_item(
        &self,
        service: String,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) {
        let id = if service.starts_with('/') {
            format!("{}{}", header.sender().unwrap(), service)
        } else {
            format!("{service}/StatusNotifierItem")
        };
        let mut items = self.0.lock().unwrap();
        if !items.contains(&id) {
            items.push(id)
        }
    }
    fn register_status_notifier_host(&self, _host: String) {}
    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }
}
#[derive(Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub icon: Option<Pixmap>,
    pub attention: bool,
    pub menu_only: bool,
}
type Images = Vec<(i32, i32, Vec<u8>)>;
fn decode(images: Images) -> Option<Pixmap> {
    let (w, h, data) = images
        .into_iter()
        .filter(|(w, h, d)| {
            (1..=512).contains(w)
                && (1..=512).contains(h)
                && d.len() == (*w * *h * 4) as usize
                && d.as_chunks::<4>().0.iter().any(|p| p[0] > 0)
        })
        .min_by_key(|p| p.0.abs_diff(32))?;
    let mut pix = Pixmap::new(w as _, h as _)?;
    for (dst, p) in pix
        .pixels_mut()
        .iter_mut()
        .zip(data.as_chunks::<4>().0.iter())
    {
        *dst = tiny_skia::ColorU8::from_rgba(p[1], p[2], p[3], p[0]).premultiply();
    }
    Some(pix)
}
fn named(name: &str) -> Option<Pixmap> {
    let roots = std::env::split_paths(
        &std::env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into()),
    )
    .collect::<Vec<_>>();
    super::apps::icon(&super::apps::icon_path(name, &roots)?)
}
fn endpoint(id: &str) -> (&str, &str) {
    id.split_at(id.find('/').unwrap_or(id.len()))
}
fn read(c: &Connection, id: String) -> Option<Item> {
    let (dest, path) = endpoint(&id);
    let props: HashMap<String, OwnedValue> =
        Proxy::new(c, dest, path, "org.freedesktop.DBus.Properties")
            .ok()?
            .call("GetAll", &(SNI,))
            .ok()?;
    let text = |key: &str| {
        props
            .get(key)
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or("")
    };
    let attention = text("Status") == "NeedsAttention";
    let icon = |prefix: &str| {
        props
            .get(&format!("{prefix}Pixmap"))
            .and_then(|v| Images::try_from(v.clone()).ok())
            .and_then(decode)
            .or_else(|| named(text(&format!("{prefix}Name"))))
    };
    let icon = attention
        .then(|| icon("AttentionIcon"))
        .flatten()
        .or_else(|| icon("Icon"));
    let title = [text("Title"), text("Id"), dest]
        .into_iter()
        .find(|s| !s.is_empty())?
        .to_owned();
    let menu_only = props
        .get("ItemIsMenu")
        .and_then(|v| bool::try_from(v).ok())
        .unwrap_or(false);
    Some(Item {
        id,
        title,
        icon,
        attention,
        menu_only,
    })
}
pub fn start(tx: Tx) {
    thread::spawn(move || {
        while let Err(e) = monitor(tx.clone()) {
            thread::sleep(Duration::from_secs(2));
            eprintln!("Nivra tray: {e}")
        }
    });
}
fn monitor(tx: Tx) -> anyhow::Result<()> {
    let reg = Registry::default();
    let c = Builder::session()?
        .method_timeout(Duration::from_secs(2))
        .serve_at(PATH, Watcher(reg.clone()))?
        .build()?;
    let mut own = false;
    let mut last = vec![];
    loop {
        own = own || c.request_name(WATCH).is_ok();
        let ids = if own {
            let names = Proxy::new(
                &c,
                "org.freedesktop.DBus",
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
            )?
            .call::<_, _, Vec<String>>("ListNames", &())?;
            let mut r = reg.lock().unwrap();
            r.retain(|id| names.iter().any(|n| n == endpoint(id).0));
            let mut ids = r.clone();
            drop(r);
            // Recover clients which didn't register again after a watcher restart.
            for name in names
                .iter()
                .filter(|n| n.starts_with("org.kde.StatusNotifierItem-"))
            {
                if ids.iter().any(|id| endpoint(id).0 == name) {
                    continue;
                }
                let owner: String = Proxy::new(
                    &c,
                    "org.freedesktop.DBus",
                    "/org/freedesktop/DBus",
                    "org.freedesktop.DBus",
                )?
                .call("GetNameOwner", &(name,))
                .unwrap_or_default();
                if !owner.is_empty() && !ids.iter().any(|id| endpoint(id).0 == owner) {
                    ids.push(format!("{name}/StatusNotifierItem"));
                }
            }
            ids
        } else {
            Proxy::new(&c, WATCH, PATH, WATCH)?
                .get_property("RegisteredStatusNotifierItems")
                .unwrap_or_default()
        };
        let items: Vec<_> = ids.into_iter().filter_map(|id| read(&c, id)).collect();
        if items != last {
            last = items.clone();
            if tx.send(Event::Tray(items)).is_err() {
                break;
            }
        }
        thread::sleep(Duration::from_secs(2));
    }
    Ok(())
}
pub struct Row {
    pub label: String,
    pub id: i32,
    pub enabled: bool,
    pub branch: bool,
}
type Props = HashMap<String, OwnedValue>;
type Layout = (i32, Props, Vec<OwnedValue>);
fn row(v: OwnedValue) -> Option<Row> {
    let (id, mut props, _): Layout = Structure::try_from(v).ok()?.try_into().ok()?;
    let mut flag = |name: &str| {
        props
            .remove(name)
            .and_then(|v| bool::try_from(v).ok())
            .unwrap_or(true)
    };
    if !flag("visible") {
        return None;
    }
    let enabled = flag("enabled");
    let mut label = String::try_from(props.remove("label")?)
        .ok()?
        .replace('_', "");
    if label.is_empty() {
        return None;
    }
    if props
        .remove("toggle-state")
        .and_then(|v| i32::try_from(v).ok())
        == Some(1)
    {
        label.insert_str(0, "✓ ")
    }
    Some(Row {
        id,
        label,
        enabled,
        branch: props.contains_key("children-display"),
    })
}
pub fn invoke(tx: Tx, item: Item, mode: crate::model::Action) {
    thread::spawn(move || {
        if let Err(e) = call(&tx, &item, mode) {
            eprintln!("{}: {e}", item.title);
            let _ = tx.send(Event::TrayError(item.title));
        }
    });
}
fn call(tx: &Tx, item: &Item, mode: crate::model::Action) -> anyhow::Result<()> {
    use crate::model::Action::*;
    let c = Builder::session()?
        .method_timeout(Duration::from_secs(3))
        .build()?;
    let (dest, path) = endpoint(&item.id);
    let p = Proxy::new(&c, dest, path, SNI)?;
    if matches!(mode, TrayOpen(_))
        && !item.menu_only
        && p.call::<_, _, ()>("Activate", &(0i32, 0i32)).is_ok()
    {
        return Ok(());
    }
    let Ok(menu) = p.get_property::<OwnedObjectPath>("Menu") else {
        return Ok(p.call("ContextMenu", &(0i32, 0i32))?);
    };
    let db = Proxy::new(&c, dest, menu.as_str(), "com.canonical.dbusmenu")?;
    if let TrayClick(id) = mode {
        return Ok(db.call("Event", &(id, "clicked", Value::I32(0), 0u32))?);
    }
    let parent = if let TrayBranch(n) = mode { n } else { 0 };
    let _ = db.call::<_, _, bool>("AboutToShow", &(parent,));
    let (_, (_, _, children)): (u32, Layout) =
        db.call("GetLayout", &(parent, 1i32, Vec::<String>::new()))?;
    let rows: Vec<_> = children.into_iter().filter_map(row).collect();
    anyhow::ensure!(!rows.is_empty(), "empty menu");
    let _ = tx.send(Event::TrayMenu(item.id.clone(), rows, parent));
    Ok(())
}
#[test]
fn argb() {
    assert!(decode(vec![(2, 2, vec![0; 4])]).is_none());
    assert!(decode(vec![(1, 1, vec![0; 4])]).is_none());
    assert_eq!(
        decode(vec![(1, 1, vec![255, 7, 8, 9])]).unwrap().data(),
        [7, 8, 9, 255]
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TestItem;
    #[zbus::interface(name = "org.kde.StatusNotifierItem")]
    impl TestItem {
        #[zbus(property)]
        fn title(&self) -> String {
            "L0reVPN".into()
        }
        #[zbus(property)]
        fn icon_pixmap(&self) -> Images {
            vec![(1, 1, vec![255, 7, 8, 9])]
        }
        #[zbus(property)]
        fn menu(&self) -> OwnedObjectPath {
            "/Menu".try_into().unwrap()
        }
        fn activate(&self, _x: i32, _y: i32) {}
    }
    struct Menu;
    #[zbus::interface(name = "com.canonical.dbusmenu")]
    impl Menu {
        fn get_layout(&self, _id: i32, _depth: i32, _names: Vec<String>) -> (u32, Layout) {
            let props = Props::from([(
                "label".into(),
                OwnedValue::try_from(Value::from("_Show")).unwrap(),
            )]);
            let child =
                OwnedValue::try_from(Value::from((1i32, props, Vec::<OwnedValue>::new()))).unwrap();
            (1, (0, Props::new(), vec![child]))
        }
        fn event(&self, _id: i32, _event: String, _value: OwnedValue, _stamp: u32) {}
    }
    #[test]
    #[ignore = "run under dbus-run-session"]
    fn session() {
        use crate::model::Action::*;
        let reg = Registry::default();
        let host = Builder::session()
            .unwrap()
            .serve_at(PATH, Watcher(reg.clone()))
            .unwrap()
            .name(WATCH)
            .unwrap()
            .build()
            .unwrap();
        let app = Builder::session()
            .unwrap()
            .name("org.kde.StatusNotifierItem-3691-0")
            .unwrap()
            .serve_at("/StatusNotifierItem", TestItem)
            .unwrap()
            .serve_at("/Menu", Menu)
            .unwrap()
            .build()
            .unwrap();
        let watcher = Proxy::new(&app, WATCH, PATH, WATCH).unwrap();
        watcher
            .call::<_, _, ()>("RegisterStatusNotifierItem", &("/StatusNotifierItem",))
            .unwrap();
        let item = read(&host, reg.lock().unwrap()[0].clone()).unwrap();
        assert_eq!(item.title, "L0reVPN");
        assert!(item.icon.is_some());
        let (tx, rx) = smithay_client_toolkit::reexports::calloop::channel::channel();
        call(&tx, &item, TrayOpen(0)).unwrap();
        call(&tx, &item, TrayMenu(0)).unwrap();
        let Event::TrayMenu(_, rows, _) = rx.try_recv().unwrap() else {
            panic!()
        };
        assert_eq!(rows[0].label, "Show");
        call(&tx, &item, TrayClick(1)).unwrap();
        drop(watcher);
        host.release_name(WATCH).unwrap();
        start(tx);
        for _ in 0..50 {
            if let Ok(Event::Tray(items)) = rx.try_recv() {
                assert_eq!(items.len(), 1);
                assert_eq!(items[0].title, "L0reVPN");
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        panic!("no rediscovery");
    }
}
