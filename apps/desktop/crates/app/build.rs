//! Puts the Lanjut icon and the version data in the exe, and lists the icons of
//! the interface. GPUI takes the window icon from the resource with id 1.

use std::fmt::Write as _;
use std::path::PathBuf;

/// Writes `(path, bytes)` pairs for `icons.rs`.
fn list_icons() {
    let folder = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/icons");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut names: Vec<_> = std::fs::read_dir(&folder)
        .expect("the icons are in the repository")
        .filter_map(|file| file.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".svg"))
        .collect();
    names.sort();
    let mut list = String::from("&[\n");
    for name in names {
        let path = folder.join(&name);
        writeln!(list, "(\"lanjut/{name}\", include_bytes!({path:?})),").unwrap();
    }
    list.push(']');
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icons.rs");
    std::fs::write(out, list).expect("the build folder is writable");
}

fn main() {
    let icon = "../../../web/public/favicon.ico";
    println!("cargo:rerun-if-changed={icon}");
    println!("cargo:rerun-if-changed=build.rs");
    list_icons();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon_with_id(icon, "1")
        .set("CompanyName", "Lanjut")
        .set("ProductName", "Lanjut")
        .set("FileDescription", "Lanjut")
        .set("OriginalFilename", "lanjut-desktop.exe")
        .set("LegalCopyright", "AGPL-3.0-only");
    if let Err(error) = resource.compile() {
        panic!("could not build the Windows resources: {error}");
    }
}
