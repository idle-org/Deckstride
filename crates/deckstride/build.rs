fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Windows shows FileDescription in "Open with" and default-app lists; it would
        // otherwise default to the crate description instead of the application name.
        winresource::WindowsResource::new()
            .set_icon("assets/app-icon.ico")
            .set("FileDescription", "Deckstride")
            .set("ProductName", "Deckstride")
            .compile()
            .expect("Could not embed the Windows application icon");
    }
}
