fn main() {
    println!("cargo:rerun-if-env-changed=NIVRA_WALL_DIR");
    println!("cargo:rustc-check-cfg=cfg(nivra_walls)");
    if let Some(dir) = std::env::var_os("NIVRA_WALL_DIR") {
        let path = std::fs::canonicalize(dir).expect("Invalid NIVRA_WALL_DIR");
        println!("cargo:rerun-if-changed={}", path.display());
        println!("cargo:rustc-env=NIVRA_WALL_DIR={}", path.display());
        println!("cargo:rustc-cfg=nivra_walls");
    }
}
