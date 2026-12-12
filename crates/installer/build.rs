fn main() {
    println!("cargo::rustc-check-cfg=cfg(comet_bundled_desktop)");
    println!("cargo:rerun-if-env-changed=COMET_DESKTOP_BIN");
    println!("cargo:rerun-if-changed=../desktop/assets/icon.ico");
    println!("cargo:rerun-if-changed=../desktop/assets/icon.png");

    if let Ok(path) = std::env::var("COMET_DESKTOP_BIN")
        && !path.trim().is_empty()
    {
        println!("cargo:rustc-cfg=comet_bundled_desktop");
    }

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../desktop/assets/icon.ico");
        res.set("ProductName", "Comet Setup");
        res.set("FileDescription", "Comet Desktop Installer");
        if let Err(err) = res.compile() {
            println!("cargo:warning=failed to embed Windows setup icon: {err}");
        }
    }
}
