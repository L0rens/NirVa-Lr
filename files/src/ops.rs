use gtk::{gio, prelude::*};
use std::{path::Path, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub fn valid(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\0'])
}
pub fn transfer(
    src: &gio::File,
    dir: &gio::File,
    moving: bool,
    progress: &mut dyn FnMut(i64, i64),
) -> Result<()> {
    let path = src.path().ok_or("Источник должен быть локальным")?;
    let dst = dir.path().ok_or("Выбери локальную папку")?.canonicalize()?;
    let target = dst.join(path.file_name().ok_or("Нельзя копировать корень")?);
    let meta = path.symlink_metadata()?;
    if meta.is_dir() && dst.starts_with(path.canonicalize()?) {
        return Err("Папку нельзя поместить внутрь себя".into());
    }
    if !meta.is_dir() && !meta.is_file() && !meta.is_symlink() {
        return Err("Особый файл пропущен".into());
    }
    if target.try_exists()? || target.is_symlink() {
        return Err(format!("Уже существует — {}", target.display()).into());
    }
    let to = gio::File::for_path(&target);
    let flags = gio::FileCopyFlags::NOFOLLOW_SYMLINKS;
    if moving {
        src.move_(&to, flags, gio::Cancellable::NONE, Some(progress))?;
    } else if meta.is_dir() {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().mode(0o700).create(&target)?;
        for item in std::fs::read_dir(path)? {
            transfer(&gio::File::for_path(item?.path()), &to, false, progress)?;
        }
    } else {
        src.copy(&to, flags, gio::Cancellable::NONE, Some(progress))?;
    }
    Ok(())
}

pub fn disk(path: &Path) -> Option<(u64, u64)> {
    let f = gio::File::for_path(path);
    let info = f
        .query_filesystem_info("filesystem::size,filesystem::free", gio::Cancellable::NONE)
        .ok()?;
    let size = info.attribute_uint64("filesystem::size");
    let free = info.attribute_uint64("filesystem::free");
    (size > 0).then_some((size, free))
}

pub fn run(
    files: Vec<gio::File>,
    dest: Option<gio::File>,
    moving: bool,
    send: std::sync::mpsc::Sender<(f64, String)>,
) -> Result<()> {
    let count = files.len();
    for (i, file) in files.into_iter().enumerate() {
        if let Some(dir) = &dest {
            let start = Instant::now();
            let mut last = None;
            transfer(&file, dir, moving, &mut |n, total| {
                if total > 0 && last.is_none_or(|t: Instant| t.elapsed().as_millis() > 65) {
                    last = Some(Instant::now());
                    let speed = n as f64 / 1048576. / start.elapsed().as_secs_f64().max(0.01);
                    let _ = send.send((
                        (i as f64 + n as f64 / total as f64) / count as f64,
                        format!("{} / {count}   ·   {speed:.1} МиБ/с", i + 1),
                    ));
                }
            })?;
        } else {
            file.trash(gio::Cancellable::NONE)?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_operations() {
        let root = std::env::temp_dir().join(format!("nivra-files-test-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = root.join("dir");
        std::fs::create_dir(&dir).unwrap();
        let src = root.join("данные");
        std::fs::write(&src, "123").unwrap();
        let d = gio::File::for_path(&dir);
        let s = gio::File::for_path(&src);
        let mut cb = |_, _| {};
        transfer(&s, &d, false, &mut cb).unwrap();
        assert!(transfer(&s, &d, true, &mut cb).is_err());
        assert!(src.exists());
        assert!(transfer(&d, &d, false, &mut cb).is_err());
        assert_eq!(std::fs::read(dir.join("данные")).unwrap(), b"123");
        assert!(!valid("../bad") && !valid("..") && valid("имя"));
        std::fs::remove_dir_all(root).unwrap()
    }
}
