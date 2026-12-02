fn main() {
    println!("cargo:rerun-if-changed=assets/markion-logo.svg");
    println!("cargo:rerun-if-changed=assets/markion.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        // Static Oniguruma exports trigger unused .lib and .exp outputs for
        // the executable. Rustc can misreport localized progress as a warning.
        println!("cargo:rustc-link-arg=/NOIMPLIB");
        println!("cargo:rustc-link-arg=/NOEXP");
    }

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/markion.ico");
        resource.set("FileDescription", "Markion Markdown Editor");
        resource.set("ProductName", "Markion");
        resource
            .compile()
            .expect("failed to embed Windows application icon");
    }
}
