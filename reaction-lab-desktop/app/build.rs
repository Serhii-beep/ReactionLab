fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");

    embed_windows_resources();
}

#[cfg(windows)]
fn embed_windows_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();

    resource
        .set_icon("assets/app-icon.ico")
        .set("ProductName", "ReactionLab")
        .set("FileDescription", "ReactionLab")
        .set("LegalCopyright", "Copyright (c) 2026 Serhii Peshko");

    if let Err(error) = resource.compile() {
        panic!("The Windows resources didn't compile: {error}.");
    }
}

#[cfg(not(windows))]
fn embed_windows_resources() {}
