//! Compares the layer with the traits of GPUI. A method with a body in the trait
//! gives no error when the layer forgets it: GPUI then takes that body, and the
//! answer of the Linux window gets lost. So this reads the source of GPUI that
//! the app is built from.

use std::path::PathBuf;

const LAYER: &str = include_str!("../layer.rs");
const WINDOW: &str = include_str!("window.rs");
const INPUT: &str = include_str!("input.rs");

/// What the layer leaves out, and why.
const LEFT_OUT: [(&str, &str); 9] = [
    ("update_jump_list", "only Windows has one"),
    (
        "attach_native_view",
        "it is unsafe, and Linux has the body of the trait",
    ),
    ("read_from_find_pasteboard", "only on macOS"),
    ("write_to_find_pasteboard", "only on macOS"),
    ("write_credentials_if_not_exists", "only on macOS"),
    ("set_traffic_light_position", "only on macOS"),
    ("set_native_titlebar_visibility", "only on macOS"),
    ("get_raw_handle", "only on Windows"),
    // `as_test` and `render_to_image` are for the tests of GPUI itself.
    ("as_test", "only in tests"),
];
const ONLY_IN_TESTS: &str = "render_to_image";

/// The words in a declaration that say that a place or a size goes through it.
const PLACES: [&str; 8] = [
    "Pixels",
    "WindowBounds",
    "WindowInsets",
    "WindowParams",
    "PlatformInput)",
    "PlatformDisplay",
    "PlatformInputHandler",
    "scale_factor(",
];
/// Screens have the points of the desktop (see `Desktop`), and the scale of the
/// text is not the one of the window.
const AS_THEY_ARE: [&str; 3] = ["displays", "primary_display", "text_scale_factor"];

/// The source of GPUI, as cargo keeps it for the build.
fn source() -> String {
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = home.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".cargo")));
    let registry = home.unwrap().join("registry/src");
    let lock = include_str!("../../../../../Cargo.lock");
    let version = lock.split("name = \"gpui\"\nversion = \"").nth(1).unwrap();
    let version = version.split('"').next().unwrap();
    let folders = std::fs::read_dir(&registry).expect("cargo keeps the sources here");
    let files = folders.map(|folder| {
        let folder = folder.unwrap().path();
        folder.join(format!("gpui-{version}/src/platform.rs"))
    });
    let file = files.into_iter().find(|file| file.exists());
    std::fs::read_to_string(file.expect("the source of GPUI")).unwrap()
}

/// The part of a file from a mark to the first line that closes it.
fn part<'a>(source: &'a str, from: &str) -> &'a str {
    let at = source
        .find(from)
        .unwrap_or_else(|| panic!("no {from} in GPUI"));
    let rest = &source[at..];
    &rest[..rest.find("\n}\n").unwrap()]
}

/// The name of each method at the first level, and its declaration.
fn methods(of: &str) -> Vec<(&str, &str)> {
    let starts = ["\n    fn ", "\n    unsafe fn ", "\n        fn "];
    let mut found: Vec<_> = starts
        .iter()
        .flat_map(|start| of.match_indices(start).map(|(at, it)| at + it.len()))
        .collect();
    found.sort_unstable();
    let method = |at: usize| {
        let rest = &of[at..];
        let name = rest.split('(').next().unwrap();
        let end = rest.find(['{', ';']).unwrap();
        (name, &rest[..end])
    };
    found.into_iter().map(method).collect()
}

fn is_left_out(name: &str) -> bool {
    name == ONLY_IN_TESTS || LEFT_OUT.iter().any(|(left, _)| *left == name)
}

#[test]
fn the_layer_has_each_method_of_gpui() {
    let source = source();
    for (of, from, ours, least) in [
        ("Platform", "pub trait Platform: ", LAYER, 80),
        ("PlatformWindow", "pub trait PlatformWindow: ", WINDOW, 100),
        ("InputHandler", "pub trait InputHandler: ", INPUT, 18),
    ] {
        let wanted = methods(part(&source, from));
        assert!(wanted.len() >= least, "{of}: only {} found", wanted.len());
        let ours: Vec<_> = methods(ours).into_iter().map(|(name, _)| name).collect();
        let missing: Vec<_> = wanted
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| !is_left_out(name) && !ours.contains(name))
            .collect();
        assert!(missing.is_empty(), "{of}: the layer lacks {missing:?}");
    }
}

/// A method that `pass!` writes changes nothing, so none of them may have a
/// place or a size.
#[test]
fn no_place_goes_through_unchanged() {
    let source = source();
    for (from, ours) in [
        ("pub trait Platform: ", LAYER),
        ("pub trait PlatformWindow: ", WINDOW),
    ] {
        let passed = ours.split("\n    pass! {").nth(1).unwrap();
        let passed: Vec<_> = methods(passed).into_iter().map(|(name, _)| name).collect();
        assert!(passed.len() > 60);
        for (name, line) in methods(part(&source, from)) {
            let has_place = PLACES.iter().any(|word| line.contains(word));
            let may = !has_place || AS_THEY_ARE.contains(&name);
            assert!(may || !passed.contains(&name), "{name} passes a place on");
        }
    }
}
