mod ops;
use gio::{File, FileInfo};
use gtk::{
    Orientation::{Horizontal as H, Vertical as V},
    gdk, gio, glib,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};
type Row = gtk::Box;
fn row(o: gtk::Orientation, g: i32, class: &str) -> Row {
    let b = Row::new(o, g);
    if !class.is_empty() {
        b.add_css_class(class)
    }
    b
}
fn label(t: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(t)
        .xalign(0.)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}
fn icon(name: &str, size: i32) -> gtk::Image {
    gtk::Image::builder()
        .icon_name(name)
        .pixel_size(size)
        .build()
}
fn btn(parent: &Row, img: &str, tip: &str, f: impl Fn() + 'static) -> gtk::Button {
    let b = gtk::Button::new();
    b.set_tooltip_text(Some(tip));
    b.set_child(Some(&icon(img, 18)));
    b.connect_clicked(move |_| f());
    parent.append(&b);
    b
}
fn named(p: &Row, img: &str, t: &str, f: impl Fn() + 'static) -> gtk::Button {
    let b = btn(p, img, t, f);
    let r = row(H, 12, "");
    r.append(&icon(img, 18));
    r.append(&label(t));
    b.set_child(Some(&r));
    b
}
fn home() -> File {
    File::for_path(glib::home_dir())
}
fn name(d: &File) -> String {
    if d.equal(&home()) {
        return "Домашняя".into();
    }
    if d.uri() == "trash:///" {
        return "Корзина".into();
    }
    d.basename()
        .map(|p| p.to_string_lossy().into())
        .unwrap_or_else(|| "/".into())
}
fn data() -> PathBuf {
    glib::user_data_dir().join("nivra")
}
fn theme() -> (&'static str, String) {
    let theme = std::fs::read_to_string(data().join("preset")).unwrap_or_default();
    let c = std::fs::read_to_string(glib::user_config_dir().join("hypr/nivra.toml"))
        .unwrap_or_default();
    let fallback = c
        .lines()
        .filter_map(|s| s.split_once('='))
        .find(|(k, _)| k.trim() == "theme")
        .map(|(_, v)| v.trim().trim_matches('"'))
        .unwrap_or("sumire");
    let n = match theme.trim() {
        "" | "config" => fallback,
        s => s,
    };
    let (name, colors) = match n.to_lowercase().as_str() {
        "fireside" => ("Fireside", "261d22 453032 fff0db dec0ab 301c1d ffc787"),
        "asa" => ("Asa", "efeaf1 e1d9e8 352e40 685870 fff9ff 765887"),
        "momiji" => ("Momiji", "f5ebd9 e9dcc6 332925 705548 fff8ea ad3f25"),
        "sakura" => ("Sakura", "fff4f8 f3dfea 422a40 76546b fff7fa a33164"),
        "momo" => ("Momo", "312426 493237 ffede4 e0bfb4 311e23 ffb397"),
        _ => ("Sumire", "241933 38264c f7ebff cab4dc 251733 daa6ff"),
    };
    (
        name,
        ["base", "raised", "fg", "muted", "ink", "accent"]
            .iter()
            .zip(colors.split_whitespace())
            .map(|(k, v)| format!("@define-color {k} #{v};\n"))
            .collect::<String>()
            + include_str!("style.css"),
    )
}
#[derive(Clone)]
struct Tab {
    dir: File,
    back: Vec<File>,
    ahead: Vec<File>,
}
impl Tab {
    fn new(dir: File) -> Self {
        Self {
            dir,
            back: vec![],
            ahead: vec![],
        }
    }
}
struct Ui {
    win: gtk::ApplicationWindow,
    tabs: RefCell<Vec<Tab>>,
    current: Cell<usize>,
    bar: Row,
    crumbs: Row,
    dir: gtk::DirectoryList,
    view: gtk::GridView,
    sel: gtk::MultiSelection,
    scroll: gtk::ScrolledWindow,
    find: gtk::SearchEntry,
    filter: gtk::CustomFilter,
    sorter: gtk::CustomSorter,
    sort: Rc<Cell<u8>>,
    hidden: Rc<Cell<bool>>,
    list: Cell<bool>,
    size: Cell<i32>,
    info: gtk::Label,
    status: gtk::Label,
    progress: gtk::ProgressBar,
    busy: Cell<bool>,
    cut: RefCell<Vec<File>>,
    places: RefCell<Vec<(File, gtk::Button)>>,
    motion: Cell<bool>,
}
macro_rules! go {($u:ident,$method:ident $(,$arg:expr)*)=>{{let weak=$u.downgrade_ui(); move ||if let Some(ui)=weak.upgrade(){ui.$method($($arg),*);}}}}
fn file(i: &FileInfo) -> File {
    i.attribute_object("standard::file")
        .unwrap()
        .downcast()
        .unwrap()
}
fn info(o: &glib::Object) -> &FileInfo {
    o.downcast_ref().unwrap()
}
impl Ui {
    fn downgrade_ui(self: &Rc<Self>) -> std::rc::Weak<Self> {
        Rc::downgrade(self)
    }
    fn here(&self) -> File {
        self.tabs.borrow()[self.current.get()].dir.clone()
    }
    fn selected(&self) -> Vec<File> {
        let s = self.sel.selection();
        (0..s.size())
            .filter_map(|i| self.sel.item(s.nth(i as u32)))
            .map(|o| file(info(&o)))
            .collect()
    }
    fn msg(&self, t: &str) {
        self.status.set_text(t);
        self.status.set_tooltip_text(Some(t))
    }
    fn update(&self) {
        let count = self.sel.n_items();
        let n = self.sel.selection().size();
        self.info
            .set_text(&format!("Объектов  {count}     Выбрано  {n}"));
        if let Some(e) = self.dir.error() {
            self.msg(&e.to_string())
        }
    }
    fn navigate(self: &Rc<Self>, d: File) {
        if self.here().equal(&d) {
            return;
        }
        {
            let mut tabs = self.tabs.borrow_mut();
            let t = &mut tabs[self.current.get()];
            t.back.push(t.dir.clone());
            t.ahead.clear();
            t.dir = d;
        }
        self.show_dir(false)
    }
    fn history(self: &Rc<Self>, back: bool) {
        {
            let mut tabs = self.tabs.borrow_mut();
            let t = &mut tabs[self.current.get()];
            let (from, to) = if back {
                (&mut t.back, &mut t.ahead)
            } else {
                (&mut t.ahead, &mut t.back)
            };
            let Some(d) = from.pop() else { return };
            to.push(t.dir.clone());
            t.dir = d;
        }
        self.show_dir(back)
    }
    fn up(self: &Rc<Self>) {
        if let Some(p) = self.here().parent() {
            self.navigate(p)
        }
    }
    fn new_tab(self: &Rc<Self>, d: File) {
        self.tabs.borrow_mut().push(Tab::new(d));
        self.switch(self.tabs.borrow().len() - 1)
    }
    fn switch(self: &Rc<Self>, i: usize) {
        let old = self.current.replace(i);
        self.show_dir(i < old)
    }
    fn close_tab(self: &Rc<Self>, i: usize) {
        if self.tabs.borrow().len() == 1 {
            self.win.close();
            return;
        }
        self.tabs.borrow_mut().remove(i);
        let a = self.current.get();
        self.switch((a - usize::from(i < a)).min(self.tabs.borrow().len() - 1))
    }
    fn show_dir(self: &Rc<Self>, back: bool) {
        let d = self.here();
        self.find.set_text("");
        self.msg("");
        self.sel.unselect_all();
        self.dir.set_file(None::<&File>);
        self.dir.set_file(Some(&d));
        self.scroll.vadjustment().set_value(0.);
        while let Some(c) = self.bar.first_child() {
            self.bar.remove(&c)
        }
        for (i, t) in self.tabs.borrow().iter().enumerate() {
            let b = row(H, 0, "tab");
            if i == self.current.get() {
                b.add_css_class("current")
            }
            let title = named(&b, "folder-symbolic", &name(&t.dir), go!(self, switch, i));
            title
                .child()
                .unwrap()
                .last_child()
                .unwrap()
                .downcast::<gtk::Label>()
                .unwrap()
                .set_max_width_chars(15);
            btn(
                &b,
                "window-close-symbolic",
                "Закрыть вкладку",
                go!(self, close_tab, i),
            );
            self.bar.append(&b);
        }
        while let Some(c) = self.crumbs.first_child() {
            self.crumbs.remove(&c)
        }
        let mut chain = vec![d.clone()];
        while chain.len() < 4 && !chain.last().unwrap().equal(&home()) {
            let Some(p) = chain.last().unwrap().parent() else {
                break;
            };
            chain.push(p);
        }
        for p in chain.into_iter().rev() {
            let b = gtk::Button::new();
            let l = label(&name(&p));
            l.set_max_width_chars(13);
            b.set_child(Some(&l));
            b.set_tooltip_text(Some(&p.parse_name()));
            let destination = p.clone();
            let f = go!(self, navigate, destination.clone());
            b.connect_clicked(move |_| f());
            self.crumbs.append(&b);
            if p != d {
                self.crumbs.append(&icon("go-next-symbolic", 12))
            }
        }
        for (p, b) in self.places.borrow().iter() {
            if p.equal(&d) {
                b.add_css_class("on")
            } else {
                b.remove_css_class("on")
            }
        }
        self.animate(back);
    }
    fn animate(&self, back: bool) {
        if !self.motion.get() {
            return;
        }
        self.view.remove_css_class("forward");
        self.view.remove_css_class("backward");
        let v = self.view.clone();
        v.add_tick_callback(move |w, _| {
            w.add_css_class(if back { "backward" } else { "forward" });
            glib::ControlFlow::Break
        });
    }
    fn open(self: &Rc<Self>, i: &FileInfo) {
        let f = file(i);
        if i.file_type() == gio::FileType::Directory {
            self.navigate(f)
        } else if let Err(e) =
            gio::AppInfo::launch_default_for_uri(&f.uri(), None::<&gio::AppLaunchContext>)
        {
            self.msg(&e.to_string())
        }
    }
    fn preview(&self) {
        let Some(obj) = self.sel.item(self.sel.selection().minimum()) else {
            return;
        };
        let info = info(&obj);
        let f = file(info);
        let mime = info.content_type().unwrap_or_default();
        let popup = gtk::Window::builder()
            .transient_for(&self.win)
            .title(info.display_name())
            .default_width(760)
            .default_height(500)
            .build();
        if mime.starts_with("image/") {
            let img = gtk::Picture::new();
            popup.set_child(Some(&img));
            let weak = img.downgrade();
            glib::spawn_future_local(async move {
                if let Ok(stream) = f.read_future(glib::Priority::DEFAULT).await
                    && let Ok(buf) = gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(
                        &stream, 1440, 900, true,
                    )
                    .await
                    && let Some(img) = weak.upgrade()
                {
                    img.set_paintable(Some(&gdk::Texture::for_pixbuf(&buf)));
                }
            });
        } else if mime.starts_with("video/") {
            let video = gtk::Video::for_file(Some(&f));
            video.set_autoplay(true);
            popup.set_child(Some(&video));
        } else if mime.starts_with("text/") && info.size() < 2_000_000 {
            let text = gtk::TextView::builder()
                .editable(false)
                .wrap_mode(gtk::WrapMode::WordChar)
                .left_margin(16)
                .top_margin(12)
                .build();
            popup.set_child(Some(&gtk::ScrolledWindow::builder().child(&text).build()));
            let weak = text.downgrade();
            glib::spawn_future_local(async move {
                if let Ok((bytes, _)) = f.load_contents_future().await
                    && let Some(text) = weak.upgrade()
                {
                    text.buffer()
                        .set_text(&String::from_utf8_lossy(&bytes).replace('\0', "�"));
                }
            });
        } else {
            self.msg("Предпросмотр недоступен для этого файла");
            return;
        }
        let keys = gtk::EventControllerKey::new();
        let weak = popup.downgrade();
        keys.connect_key_pressed(move |_, k, _, _| {
            if matches!(k, gdk::Key::Escape | gdk::Key::space)
                && let Some(p) = weak.upgrade()
            {
                p.close();
            }
            glib::Propagation::Proceed
        });
        popup.add_controller(keys);
        popup.present();
    }
    fn copy(&self, cut: bool) {
        let files = self.selected();
        if files.is_empty() {
            return;
        }
        let list = gdk::FileList::from_array(&files);
        self.win.clipboard().set(&list);
        *self.cut.borrow_mut() = if cut { files } else { vec![] };
        self.msg(if cut {
            "Выбери папку для перемещения"
        } else {
            "Скопировано в буфер"
        })
    }
    fn paste(self: &Rc<Self>) {
        let u = self.clone();
        let dir = u.here();
        glib::spawn_future_local(async move {
            match u
                .win
                .clipboard()
                .read_value_future(gdk::FileList::static_type(), glib::Priority::DEFAULT)
                .await
                .ok()
                .and_then(|v| v.get::<gdk::FileList>().ok())
            {
                Some(list) => {
                    let files = list.files();
                    let moving = u.cut.borrow().len() == files.len()
                        && u.cut.borrow().iter().zip(&files).all(|(a, b)| a.equal(b));
                    u.run(files, Some(dir), moving);
                }
                None => u.msg("В буфере нет файлов"),
            }
        });
    }
    fn run(self: &Rc<Self>, files: Vec<File>, dest: Option<File>, moving: bool) {
        if files.is_empty() {
            return;
        }
        if self.busy.replace(true) {
            self.msg("Дождись завершения текущей операции");
            return;
        }
        self.progress.set_fraction(0.);
        self.progress.set_visible(true);
        self.msg("Выполняется…");
        let (tx, rx) = std::sync::mpsc::channel();
        let paths = files
            .iter()
            .map(|f| f.uri().to_string())
            .collect::<Vec<_>>();
        let uri = dest.map(|f| f.uri().to_string());
        std::thread::spawn(move || {
            let items = paths.iter().map(|p| File::for_uri(p)).collect();
            let result = ops::run(items, uri.as_deref().map(File::for_uri), moving, tx.clone());
            let _ = tx.send((-1., result.err().map(|e| e.to_string()).unwrap_or_default()));
        });
        let u = self.clone();
        glib::timeout_add_local(Duration::from_millis(32), move || {
            for (progress, text) in rx.try_iter() {
                if progress < 0. {
                    u.busy.set(false);
                    u.progress.set_visible(false);
                    if moving {
                        u.cut.borrow_mut().clear()
                    }
                    u.msg(if text.is_empty() {
                        "Готово"
                    } else {
                        &text
                    });
                    return glib::ControlFlow::Break;
                }
                u.msg(&text);
                u.progress.set_fraction(progress.clamp(0., 1.))
            }
            glib::ControlFlow::Continue
        });
    }
    fn dialog(self: &Rc<Self>, mode: &'static str) {
        let files = self.selected();
        let d = self.here();
        let old = files.first().cloned();
        let title = match mode {
            "rename" if files.len() == 1 => "Переименовать",
            "mkdir" => "Новая папка",
            "path" => "Перейти к папке",
            "trash" if !files.is_empty() => "Переместить в корзину?",
            _ => return,
        };
        let dlg = gtk::Window::builder()
            .transient_for(&self.win)
            .modal(true)
            .title(title)
            .default_width(420)
            .build();
        let body = row(V, 14, "body");
        for set in [
            Row::set_margin_top,
            Row::set_margin_bottom,
            Row::set_margin_start,
            Row::set_margin_end,
        ] {
            set(&body, 18);
        }
        dlg.set_child(Some(&body));
        let actions = row(H, 10, "");
        actions.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label("Отмена");
        let ok = gtk::Button::with_label(if mode == "trash" {
            "В корзину"
        } else {
            "Готово"
        });
        ok.add_css_class("on");
        actions.append(&cancel);
        actions.append(&ok);
        let w = dlg.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(win) = w.upgrade() {
                win.close()
            }
        });
        let entry = gtk::Entry::builder().activates_default(true).build();
        if mode == "trash" {
            body.append(&label(&format!("Выбрано объектов — {}", files.len())))
        } else {
            body.append(&entry);
            dlg.set_default_widget(Some(&ok));
            if mode == "rename" {
                entry.set_text(&name(old.as_ref().unwrap()))
            } else if mode == "path" {
                entry.set_text(&d.parse_name())
            }
            entry.select_region(0, -1);
        }
        let u = self.clone();
        body.append(&actions);
        let w = dlg.downgrade();
        ok.connect_clicked(move |_| {
            let Some(win) = w.upgrade() else { return };
            {
                let v = entry.text();
                if mode == "trash" {
                    u.run(files.clone(), None, false)
                } else if mode == "path" {
                    let p = File::for_commandline_arg(v.as_str());
                    if p.query_file_type(gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE)
                        == gio::FileType::Directory
                    {
                        u.navigate(p)
                    } else {
                        u.msg("Папка не найдена")
                    }
                } else if !ops::valid(&v) {
                    u.msg("Недопустимое имя")
                } else {
                    let result = if mode == "rename" {
                        old.as_ref()
                            .unwrap()
                            .set_display_name(&v, gio::Cancellable::NONE)
                            .map(|_| ())
                    } else {
                        d.child(v.as_str()).make_directory(gio::Cancellable::NONE)
                    };
                    if let Err(e) = result {
                        u.msg(&e.to_string())
                    }
                }
            }
            win.close()
        });
        dlg.present()
    }
    fn archive(&self, extract: bool) {
        let paths: Vec<_> = self.selected().iter().filter_map(File::path).collect();
        if paths.is_empty() {
            return;
        }
        if let Err(e) = std::process::Command::new("file-roller")
            .arg(if extract { "--extract" } else { "--add" })
            .args(paths)
            .spawn()
            .map(|mut c| std::thread::spawn(move || c.wait()))
        {
            self.msg(&e.to_string());
        }
    }
    fn favorite(&self) {
        let path = data().join("files-favorites");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let uri = self.here().uri();
        let mut lines: Vec<_> = text.lines().collect();
        if lines.contains(&uri.as_str()) {
            lines.retain(|l| *l != uri.as_str());
        } else {
            lines.push(uri.as_str());
        }
        match std::fs::create_dir_all(data()).and_then(|_| std::fs::write(path, lines.join("\n"))) {
            Ok(()) => self.msg("Избранное обновлено"),
            Err(e) => self.msg(&e.to_string()),
        }
    }
    fn context(self: &Rc<Self>, anchor: &Row) {
        let popup = gtk::Popover::new();
        popup.set_parent(anchor);
        let menu = row(V, 2, "");
        for (img, text, act) in [
            ("edit-copy-symbolic", "Копировать", 0),
            ("edit-cut-symbolic", "Вырезать", 1),
            ("edit-paste-symbolic", "Вставить", 2),
            ("document-edit-symbolic", "Переименовать", 3),
            ("folder-new-symbolic", "Новая папка", 4),
            ("package-x-generic-symbolic", "Создать архив…", 6),
            ("folder-open-symbolic", "Распаковать…", 7),
            ("user-trash-symbolic", "В корзину", 5),
        ] {
            let p = popup.downgrade();
            let u = self.clone();
            named(&menu, img, text, move || {
                if let Some(p) = p.upgrade() {
                    p.popdown()
                }
                match act {
                    0 => u.copy(false),
                    1 => u.copy(true),
                    2 => u.paste(),
                    3 => u.dialog("rename"),
                    4 => u.dialog("mkdir"),
                    6 | 7 => u.archive(act == 7),
                    _ => u.dialog("trash"),
                }
            });
        }
        popup.set_child(Some(&menu));
        popup.connect_closed(|p| p.unparent());
        popup.popup();
    }
    fn factory(self: &Rc<Self>) {
        let fac = gtk::SignalListItemFactory::new();
        let weak = self.downgrade_ui();
        fac.connect_bind(move |_, obj| {
            let Some(u) = weak.upgrade() else { return };
            let item = obj.downcast_ref::<gtk::ListItem>().unwrap();
            let object = item.item().unwrap();
            let i = info(&object);
            let f = file(i);
            let list = u.list.get();
            let sz = if list { 28 } else { u.size.get() };
            let tile = row(if list { H } else { V }, 10, "");
            tile.set_size_request(
                if list { 255 } else { sz + 66 },
                if list { 34 } else { sz + 48 },
            );
            tile.set_tooltip_text(Some(&i.display_name()));
            let dir = i.file_type() == gio::FileType::Directory;
            let symbol = match i.name().to_str().unwrap_or("") {
                "Desktop" => "user-desktop-symbolic",
                "Pictures" => "image-x-generic-symbolic",
                "Downloads" => "folder-download-symbolic",
                "Videos" => "video-x-generic-symbolic",
                "Documents" => "text-x-generic-symbolic",
                "Music" => "audio-x-generic-symbolic",
                "Projects" => "utilities-terminal-symbolic",
                _ => "folder-symbolic",
            };
            let pic = if dir {
                icon(symbol, sz / 3)
            } else {
                let img = gtk::Image::new();
                if let Some(ic) = i.icon() {
                    img.set_from_gicon(&ic)
                }
                img.set_pixel_size(sz);
                img
            };
            pic.add_css_class("fileicon");
            pic.set_valign(gtk::Align::Center);
            if dir && !list {
                let folder = gtk::Overlay::new();
                folder.set_halign(gtk::Align::Center);
                folder.add_css_class("fileicon");
                let shape = gtk::DrawingArea::new();
                shape.set_size_request(sz, sz);
                shape.set_draw_func(|area, cr, w, h| {
                    let c = area.color();
                    cr.scale(w as f64 / 100., h as f64 / 100.);
                    cr.set_source_rgba(c.red().into(), c.green().into(), c.blue().into(), 0.72);
                    cr.move_to(3., 43.);
                    cr.line_to(3., 24.);
                    cr.curve_to(3., 18., 6., 14., 13., 14.);
                    cr.line_to(36., 14.);
                    cr.line_to(46., 24.);
                    cr.line_to(87., 24.);
                    cr.curve_to(94., 24., 97., 27., 97., 35.);
                    cr.line_to(97., 43.);
                    cr.close_path();
                    let _ = cr.fill();
                    cr.set_source_rgb(c.red().into(), c.green().into(), c.blue().into());
                    cr.new_path();
                    for (x, y, a) in [
                        (87., 43., -1.),
                        (87., 77., 0.),
                        (13., 77., 1.),
                        (13., 43., 2.),
                    ] {
                        let k = std::f64::consts::FRAC_PI_2;
                        cr.arc(x, y, 10., a * k, (a + 1.) * k);
                    }
                    cr.close_path();
                    let _ = cr.fill();
                });
                folder.set_child(Some(&shape));
                if symbol != "folder-symbolic" {
                    pic.remove_css_class("fileicon");
                    pic.add_css_class("symbol");
                    pic.set_margin_top(sz / 5);
                    folder.add_overlay(&pic);
                }
                tile.append(&folder);
            } else {
                if dir {
                    pic.set_pixel_size(sz);
                }
                tile.append(&pic);
            }
            if !list
                && !dir
                && i.content_type().is_some_and(|s| s.starts_with("image/"))
                && i.size() < 32 * 1024 * 1024
            {
                let p = pic.downgrade();
                let file = f.clone();
                glib::spawn_future_local(async move {
                    if let Ok(stream) = file.read_future(glib::Priority::LOW).await
                        && p.upgrade().is_some()
                        && let Ok(buf) = gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(
                            &stream, sz, sz, true,
                        )
                        .await
                        && let Some(p) = p.upgrade()
                    {
                        p.set_paintable(Some(&gdk::Texture::for_pixbuf(&buf)));
                    }
                });
            }
            let l = label(&i.display_name());
            l.set_xalign(if list { 0. } else { 0.5 });
            l.set_hexpand(true);
            l.set_max_width_chars(if list { 90 } else { 19 });
            tile.append(&l);
            if list && !dir {
                let bytes = label(&glib::format_size(i.size() as u64));
                bytes.add_css_class("small");
                tile.append(&bytes)
            }
            let click = gtk::GestureClick::new();
            click.set_button(3);
            let w = u.downgrade_ui();
            let pos = item.downgrade();
            let anchor = tile.downgrade();
            click.connect_pressed(move |_, _, _, _| {
                if let (Some(u), Some(it), Some(a)) = (w.upgrade(), pos.upgrade(), anchor.upgrade())
                {
                    if !it.is_selected() {
                        u.sel.select_item(it.position(), true);
                    }
                    u.context(&a)
                }
            });
            tile.add_controller(click);
            let drag = gtk::DragSource::new();
            drag.set_actions(gdk::DragAction::COPY);
            let w = u.downgrade_ui();
            let it = item.downgrade();
            drag.connect_prepare(move |src, _, _| {
                let u = w.upgrade()?;
                let it = it.upgrade()?;
                if !it.is_selected() {
                    u.sel.select_item(it.position(), true);
                }
                let paths = u.selected();
                paths.first()?;
                let preview = gtk::WidgetPaintable::new(it.child().as_ref());
                src.set_icon(Some(&preview), 16, 16);
                Some(gdk::ContentProvider::for_value(
                    &gdk::FileList::from_array(&paths).to_value(),
                ))
            });
            let w = u.downgrade_ui();
            drag.connect_drag_begin(move |_, d| {
                if let Some(u) = w.upgrade()
                    && u.sel.selection().size() > 1
                {
                    let card = row(H, 9, "stacked");
                    card.append(&icon("edit-copy-symbolic", 22));
                    card.append(&label(&format!("Объектов — {}", u.sel.selection().size())));
                    gtk::DragIcon::for_drag(d).set_child(Some(&card));
                }
            });
            tile.add_controller(drag);
            if dir {
                let target =
                    gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
                let w = u.downgrade_ui();
                target.connect_drop(move |_, v, _, _| {
                    if let (Some(u), Ok(files)) = (w.upgrade(), v.get::<gdk::FileList>()) {
                        u.run(files.files(), Some(f.clone()), false);
                        true
                    } else {
                        false
                    }
                });
                tile.add_controller(target);
            }
            item.set_child(Some(&tile));
        });
        self.view.set_factory(Some(&fac));
    }
}
impl Ui {
    fn toggle_hidden(&self) {
        self.hidden.set(!self.hidden.get());
        self.refilter()
    }
    fn refilter(&self) {
        self.filter.changed(gtk::FilterChange::Different);
        self.update()
    }
    fn layout(self: &Rc<Self>, list: bool) {
        self.list.set(list);
        self.view.set_max_columns(if list { 1 } else { 16 });
        self.factory();
        self.animate(false);
    }
    fn search(&self) {
        self.find.set_visible(!self.find.is_visible());
        if self.find.is_visible() {
            self.find.grab_focus();
        } else {
            self.find.set_text("");
            self.view.grab_focus();
        }
    }
    fn toggle_motion(&self) {
        let enabled = !self.motion.get();
        self.motion.set(enabled);
        if let Some(s) = gtk::Settings::default() {
            s.set_gtk_enable_animations(enabled)
        }
        self.msg(if enabled {
            "Анимации включены"
        } else {
            "Анимации выключены"
        });
    }
    fn change_sort(&self) {
        let n = (self.sort.get() + 1) % 3;
        self.sort.set(n);
        self.sorter.changed(gtk::SorterChange::Different);
        self.msg(["По имени", "Сначала большие", "Сначала новые"][n as usize])
    }
    fn keys(self: &Rc<Self>) {
        let k = gtk::EventControllerKey::new();
        let weak = self.downgrade_ui();
        k.set_propagation_phase(gtk::PropagationPhase::Capture);
        k.connect_key_pressed(move |_, key, _, state| {
            let Some(u) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
            use gdk::Key as K;
            if key == K::Escape && u.find.is_visible() {
                u.search();
                return glib::Propagation::Stop;
            }
            if u.find.is_visible()
                && gtk::prelude::GtkWindowExt::focus(&u.win).is_some_and(|w| w.is_ancestor(&u.find))
            {
                return glib::Propagation::Proceed;
            }
            match (ctrl, key.to_lower()) {
                (true, K::d) => u.favorite(),
                (true, K::t) => u.new_tab(u.here()),
                (true, K::w) => u.close_tab(u.current.get()),
                (true, K::c) => u.copy(false),
                (true, K::x) => u.copy(true),
                (true, K::v) => u.paste(),
                (true, K::a) => {
                    u.sel.select_all();
                }
                (true, K::h) => u.toggle_hidden(),
                (true, K::f) => u.search(),
                (true, K::l) => u.dialog("path"),
                (true, K::n) => u.dialog("mkdir"),
                (false, K::space) => u.preview(),
                (_, K::Delete) => u.dialog("trash"),
                (_, K::F2) => u.dialog("rename"),
                (_, K::F5) => u.show_dir(false),
                (_, K::BackSpace) => u.up(),
                (_, K::Left) if state.contains(gdk::ModifierType::ALT_MASK) => u.history(true),
                (_, K::Right) if state.contains(gdk::ModifierType::ALT_MASK) => u.history(false),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.win.add_controller(k);
    }
    fn places(self: &Rc<Self>, side: &Row) {
        let user = glib::home_dir();
        for (path, title, ic) in [
            ("", "Домашняя", "user-home"),
            ("Desktop", "Рабочий стол", "user-desktop"),
            ("Downloads", "Загрузки", "folder-download"),
            ("Documents", "Документы", "folder-documents"),
            ("Pictures", "Изображения", "folder-pictures"),
            ("Music", "Музыка", "folder-music"),
            ("Videos", "Видео", "folder-videos"),
            ("Projects", "Проекты", "folder"),
            ("trash", "Корзина", "user-trash"),
        ] {
            let dest = if path == "trash" {
                File::for_uri("trash:///")
            } else {
                File::for_path(user.join(path))
            };
            if path != "trash" && !user.join(path).is_dir() {
                continue;
            }
            let d = dest.clone();
            let b = named(
                side,
                &format!("{ic}-symbolic"),
                title,
                go!(self, navigate, d.clone()),
            );
            self.places.borrow_mut().push((dest, b));
        }
        let cap = label("ДИСКИ");
        cap.add_css_class("caption");
        cap.set_margin_top(18);
        cap.set_margin_start(12);
        cap.set_margin_bottom(6);
        side.append(&cap);
        for (path, title) in [
            ("/", "Система"),
            ("/mnt/ssd", "SSD"),
            ("/mnt/storage", "Storage · HDD"),
        ] {
            if path != "/"
                && !std::fs::read_to_string("/proc/self/mountinfo")
                    .unwrap_or_default()
                    .lines()
                    .any(|l| l.split_whitespace().nth(4) == Some(path))
            {
                continue;
            }
            let Some((total, free)) = ops::disk(Path::new(path)) else {
                continue;
            };
            let b = named(
                side,
                "drive-harddisk-symbolic",
                title,
                go!(self, navigate, File::for_path(path)),
            );
            b.set_tooltip_text(Some(path));
            let disk = row(V, 5, "");
            disk.set_margin_start(42);
            disk.set_margin_end(10);
            disk.set_margin_bottom(6);
            let bar = gtk::ProgressBar::new();
            bar.set_fraction(total.saturating_sub(free) as f64 / total as f64);
            disk.append(&bar);
            let text = label(&format!(
                "{} из {} свободно",
                glib::format_size(free),
                glib::format_size(total)
            ));
            text.add_css_class("small");
            disk.append(&text);
            side.append(&disk)
        }
    }
}
fn set_logo(win: &gtk::ApplicationWindow, logo: &gtk::Image, name: &str) {
    win.set_icon_name(Some(&format!("io.nivra.Files-{name}")));
    let bytes: &[u8] = match name {
        "Asa" => include_bytes!("../../assets/marks/Asa.png"),
        "Fireside" => include_bytes!("../../assets/marks/Fireside.png"),
        "Sakura" => include_bytes!("../../assets/marks/Sakura.png"),
        "Momiji" => include_bytes!("../../assets/marks/Momiji.png"),
        "Momo" => include_bytes!("../../assets/marks/Momo.png"),
        _ => include_bytes!("../../assets/marks/Sumire.png"),
    };
    if let Ok(t) = gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)) {
        logo.set_paintable(Some(&t));
    }
}
fn build(app: &gtk::Application, initial: File) {
    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Nivra Files")
        .icon_name("io.nivra.Files")
        .default_width(1140)
        .default_height(726)
        .build();
    let logo = gtk::Image::new();
    let mark = logo.clone();
    let provider = gtk::CssProvider::new();
    let mut css = theme();
    set_logo(&win, &mark, css.0);
    provider.load_from_string(&css.1);
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(&win),
        &provider,
        800,
    );
    let alive = win.downgrade();
    glib::timeout_add_local(Duration::from_millis(450), move || {
        let Some(win) = alive.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let next = theme();
        if css != next {
            css = next;
            set_logo(&win, &mark, css.0);
            provider.load_from_string(&css.1)
        }
        glib::ControlFlow::Continue
    });
    let dir = gtk::DirectoryList::new(Some("standard::*,time::modified"), None::<&File>);
    let find = gtk::SearchEntry::new();
    find.set_placeholder_text(Some("Найти в папке"));
    find.set_visible(false);
    let hidden = Rc::new(Cell::new(false));
    let vis = hidden.clone();
    let query = find.clone();
    let filter = gtk::CustomFilter::new(move |o| {
        let i = info(o);
        (vis.get() || !i.is_hidden())
            && i.display_name()
                .to_lowercase()
                .contains(&query.text().to_lowercase())
    });
    let filtered = gtk::FilterListModel::new(Some(dir.clone()), Some(filter.clone()));
    let sort = Rc::new(Cell::new(0));
    let order = sort.clone();
    let sorter = gtk::CustomSorter::new(move |a, b| {
        let (a, b) = (info(a), info(b));
        let isdir = |i: &FileInfo| i.file_type() == gio::FileType::Directory;
        isdir(b)
            .cmp(&isdir(a))
            .then_with(|| match order.get() {
                1 => b.size().cmp(&a.size()),
                2 => b
                    .attribute_uint64("time::modified")
                    .cmp(&a.attribute_uint64("time::modified")),
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| {
                a.display_name()
                    .to_lowercase()
                    .cmp(&b.display_name().to_lowercase())
            })
            .into()
    });
    let sorted = gtk::SortListModel::new(Some(filtered), Some(sorter.clone()));
    let sel = gtk::MultiSelection::new(Some(sorted));
    let view = gtk::GridView::new(Some(sel.clone()), None::<gtk::ListItemFactory>);
    view.set_min_columns(1);
    view.set_max_columns(16);
    view.set_enable_rubberband(true);
    let scroll = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hexpand(true)
        .child(&view)
        .build();
    let u = Rc::new(Ui {
        win: win.clone(),
        tabs: RefCell::new(vec![Tab::new(initial)]),
        current: Cell::new(0),
        bar: row(H, 5, ""),
        crumbs: row(H, 1, ""),
        dir,
        view,
        sel,
        scroll,
        find,
        filter,
        sorter,
        sort,
        hidden,
        list: Cell::new(false),
        size: Cell::new(82),
        info: label(""),
        status: label(""),
        progress: gtk::ProgressBar::new(),
        busy: Cell::new(false),
        cut: RefCell::new(vec![]),
        places: RefCell::new(vec![]),
        motion: Cell::new(true),
    });
    let root = row(V, 0, "body");
    win.set_child(Some(&root));
    let top = row(H, 7, "top");
    let handle = gtk::WindowHandle::new();
    handle.set_child(Some(&top));
    root.append(&handle);
    let brand = row(H, 10, "");
    brand.set_width_request(205);
    logo.set_pixel_size(36);
    brand.append(&logo);
    let title = label("Nivra Files");
    title.add_css_class("brand");
    brand.append(&title);
    top.append(&brand);
    let tabs = gtk::ScrolledWindow::builder()
        .child(&u.bar)
        .hexpand(true)
        .min_content_height(38)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build();
    top.append(&tabs);
    let w = u.downgrade_ui();
    btn(
        &top,
        "list-add-symbolic",
        "Новая вкладка",
        move || {
            if let Some(u) = w.upgrade() {
                u.new_tab(u.here())
            }
        },
    );
    top.append(&gtk::WindowControls::new(gtk::PackType::End));
    let content = row(H, 0, "");
    content.set_vexpand(true);
    root.append(&content);
    let side = row(V, 3, "side");
    side.set_width_request(204);
    let sidebar = gtk::ScrolledWindow::builder()
        .child(&side)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    content.append(&sidebar);
    u.places(&side);
    let main = row(V, 0, "");
    main.set_hexpand(true);
    content.append(&main);
    let tools = row(H, 2, "toolbar");
    main.append(&tools);
    btn(
        &tools,
        "go-previous-symbolic",
        "Назад",
        go!(u, history, true),
    );
    btn(&tools, "go-next-symbolic", "Вперёд", go!(u, history, false));
    btn(&tools, "go-up-symbolic", "Выше", go!(u, up));
    btn(
        &tools,
        "user-home-symbolic",
        "Домой",
        go!(u, navigate, home()),
    );
    tools.append(
        &gtk::ScrolledWindow::builder()
            .min_content_height(34)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(true)
            .child(&u.crumbs)
            .build(),
    );
    let star = gtk::MenuButton::builder()
        .icon_name("starred-symbolic")
        .tooltip_text("Избранное")
        .build();
    let pop = gtk::Popover::new();
    let weak = u.downgrade_ui();
    pop.connect_show(move |p| {
        let Some(u) = weak.upgrade() else { return };
        let menu = row(V, 3, "");
        let text = std::fs::read_to_string(data().join("files-favorites")).unwrap_or_default();
        let saved = text.lines().any(|l| l == u.here().uri().as_str());
        let w = p.downgrade();
        let toggle = go!(u, favorite);
        named(
            &menu,
            "starred-symbolic",
            if saved {
                "Убрать из избранного"
            } else {
                "Добавить в избранное"
            },
            move || {
                toggle();
                if let Some(p) = w.upgrade() {
                    p.popdown()
                }
            },
        );
        for uri in text.lines() {
            let d = File::for_uri(uri);
            let title = name(&d);
            let w = p.downgrade();
            let go = go!(u, navigate, d.clone());
            named(&menu, "folder-symbolic", &title, move || {
                go();
                if let Some(p) = w.upgrade() {
                    p.popdown()
                }
            });
        }
        p.set_child(Some(&menu));
    });
    star.set_popover(Some(&pop));
    tools.append(&star);
    btn(&tools, "system-search-symbolic", "Поиск", go!(u, search));
    btn(&tools, "view-grid-symbolic", "Сетка", go!(u, layout, false));
    btn(&tools, "view-list-symbolic", "Список", go!(u, layout, true));
    btn(
        &tools,
        "view-sort-ascending-symbolic",
        "Сортировка",
        go!(u, change_sort),
    );
    let menu = gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .build();
    tools.append(&menu);
    let pop = gtk::Popover::new();
    menu.set_popover(Some(&pop));
    let actions = row(V, 2, "");
    pop.set_child(Some(&actions));
    named(
        &actions,
        "folder-new-symbolic",
        "Новая папка",
        go!(u, dialog, "mkdir"),
    );
    named(&actions, "edit-paste-symbolic", "Вставить", go!(u, paste));
    named(
        &actions,
        "document-edit-symbolic",
        "Перейти по пути",
        go!(u, dialog, "path"),
    );
    named(
        &actions,
        "view-reveal-symbolic",
        "Скрытые файлы",
        go!(u, toggle_hidden),
    );
    named(
        &actions,
        "preferences-system-symbolic",
        "Переключить анимации",
        go!(u, toggle_motion),
    );
    main.append(&u.find);
    main.append(&u.scroll);
    let foot = row(H, 12, "foot");
    main.append(&foot);
    foot.append(&u.info);
    u.status.set_hexpand(true);
    foot.append(&u.status);
    u.progress.set_visible(false);
    foot.append(&u.progress);
    foot.append(&icon("zoom-out-symbolic", 16));
    let zoom = gtk::Scale::with_range(H, 44., 134., 2.);
    zoom.set_draw_value(false);
    zoom.set_value(82.);
    zoom.set_width_request(135);
    foot.append(&zoom);
    foot.append(&icon("zoom-in-symbolic", 16));
    let weak = u.downgrade_ui();
    let pending = Rc::new(Cell::new(None::<glib::SourceId>));
    zoom.connect_value_changed(move |s| {
        if let Some(u) = weak.upgrade() {
            u.size.set(s.value() as i32);
            if !u.list.get() {
                if let Some(id) = pending.take() {
                    id.remove();
                }
                let w = u.downgrade_ui();
                let clear = pending.clone();
                pending.set(Some(glib::timeout_add_local_once(
                    Duration::from_millis(55),
                    move || {
                        clear.take();
                        if let Some(u) = w.upgrade() {
                            u.factory();
                            u.animate(false);
                        }
                    },
                )));
            }
        }
    });
    let f = go!(u, refilter);
    u.find.connect_search_changed(move |_| f());
    let f = go!(u, update);
    u.sel.connect_items_changed(move |_, _, _, _| f());
    let f = go!(u, update);
    u.sel.connect_selection_changed(move |_, _, _| f());
    let f = go!(u, update);
    u.dir.connect_loading_notify(move |_| f());
    let weak = u.downgrade_ui();
    u.view.connect_activate(move |_, pos| {
        if let Some(u) = weak.upgrade()
            && let Some(i) = u.sel.item(pos)
        {
            u.open(info(&i))
        }
    });
    let weak = u.downgrade_ui();
    win.clipboard().connect_changed(move |_| {
        if let Some(u) = weak.upgrade() {
            u.cut.borrow_mut().clear()
        }
    });
    u.keys();
    u.factory();
    u.show_dir(false);
    u.update();
    let keep = RefCell::new(Some(u));
    win.connect_close_request(move |_| {
        if keep.borrow().as_ref().is_some_and(|u| u.busy.get()) {
            return glib::Propagation::Stop;
        }
        keep.take();
        glib::Propagation::Proceed
    });
    win.present();
}
fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.nivra.Files")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let initial = std::env::args_os()
        .nth(1)
        .map(File::for_commandline_arg)
        .unwrap_or_else(home);
    app.connect_activate(move |app| build(app, initial.clone()));
    app.run_with_args(&["nivra-files"])
}
