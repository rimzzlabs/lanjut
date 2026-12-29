//! Puts the Lanjut icon and the version data in the exe. GPUI takes the window
//! icon from the resource with id 1.

fn main() {
    let icon = "../../../web/public/favicon.ico";
    println!("cargo:rerun-if-changed={icon}");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon_with_id(icon, "1")
        .set("ProductName", "Lanjut")
        .set("FileDescription", "Lanjut")
        .set("LegalCopyright", "AGPL-3.0-only");
    if let Err(error) = resource.compile() {
        panic!("could not build the Windows resources: {error}");
    }
}
