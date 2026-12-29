// cargo run --release --locked --example wallpacks -- SOURCE DESTINATION
use anyhow::{Result, ensure};
use image::{
    RgbImage,
    imageops::{self, FilterType},
};
use std::{fs, path::PathBuf};
fn enhance(src: &RgbImage) -> RgbImage {
    let blur = imageops::blur(src, 1.15);
    let mut out = src.clone();
    for ((px, lo), dst) in src.pixels().zip(blur.pixels()).zip(out.pixels_mut()) {
        let difference = |i: usize| px[i] as f32 - lo[i] as f32;
        let detail = 0.2126 * difference(0) + 0.7152 * difference(1) + 0.0722 * difference(2);
        // Leave flat regions alone, limit overshoot and keep hue stable.
        let boost = (detail.abs() - 1.0).clamp(0., 14.) * detail.signum() * 0.48;
        for v in &mut dst.0 {
            *v = (*v as f32 + boost).round().clamp(0., 255.) as u8;
        }
    }
    out
}
fn main() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    ensure!(
        args.len() == 2,
        "expected source and destination directories"
    );
    for theme in ["Sumire", "Momiji", "Asa", "Sakura", "Momo"] {
        let src = image::open(args[0].join(format!("{theme}.png")))?.into_rgb8();
        ensure!(src.dimensions() == (2560, 1440), "expected QHD input");
        let qhd = enhance(&src);
        let uhd = imageops::resize(&qhd, 3840, 2160, FilterType::Lanczos3);
        for (dir, img) in [("Nivra-2K", &qhd), ("Nivra-4K", &uhd)] {
            let dest = args[1].join(dir);
            fs::create_dir_all(&dest)?;
            let file = dest.join(format!("{theme}.png"));
            ensure!(!file.exists(), "output already exists: {}", file.display());
            img.save(&file)?;
            ensure!(image::open(&file)?.into_rgb8() == *img, "PNG mismatch");
            println!("{}", file.display());
        }
    }
    Ok(())
}
