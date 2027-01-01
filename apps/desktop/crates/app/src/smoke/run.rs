//! Starts the parts of the smoke test, and one part in a window of its own.

use gpui::Styled as _;
use gpui_component::Root;

use super::*;

/// The language that the interface shows, for a look at each one.
const LANGUAGE: &str = "--language=";

async fn start(
    window: gpui::Task<gpui::Result<gpui::WindowHandle<Root>>>,
    workspace: Rc<Cell<Option<Entity<Workspace>>>>,
    folder: PathBuf,
    pictures: Option<PathBuf>,
    part: &str,
    cx: &mut AsyncApp,
) -> Check {
    let window = window.await.map_err(text)?;
    let workspace = workspace.take().ok_or("the window has no content")?;
    let smoke = Smoke {
        window: window.into(),
        workspace,
        folder,
        pictures,
    };
    if part == MEASURE {
        smoke.measure(cx).await
    } else {
        smoke.check(part, cx).await
    }
}

fn language() -> Option<String> {
    std::env::args().find_map(|argument| argument.strip_prefix(LANGUAGE).map(ToString::to_string))
}

fn pictures_folder() -> Option<PathBuf> {
    let argument = std::env::args()
        .find_map(|argument| argument.strip_prefix(PICTURES).map(ToString::to_string))?;
    Some(argument.into())
}

fn remove(folder: &Path) {
    if let Err(error) = std::fs::remove_dir_all(folder) {
        eprintln!("could not remove {}: {error}", folder.display());
    }
}

/// Runs every part, each as a program of its own. A few run at the same time,
/// because more windows than that can make Windows reset the graphics card.
pub fn run_all() -> i32 {
    let mut failed = Vec::new();
    let parts: Vec<_> = PARTS
        .into_iter()
        .chain(page_locks::PARTS)
        .chain(narrow::PARTS)
        .chain([first::PART, old_note::PART, tours::PART])
        .collect();
    for parts in parts.chunks(3) {
        let started = parts.iter().map(|part| {
            let mut program = std::process::Command::new(std::env::current_exe()?);
            program.arg(format!("{SMOKE}={part}"));
            program.args(std::env::args().filter(|argument| argument.starts_with(PICTURES)));
            program.spawn()
        });
        let started: Vec<_> = started.collect();
        for (part, program) in parts.iter().zip(started) {
            let done = program.and_then(|mut program| program.wait());
            if !done.is_ok_and(|done| done.success()) {
                failed.push(*part);
            }
        }
    }
    if failed.is_empty() {
        println!("smoke test passed");
        return 0;
    }
    eprintln!("smoke test failed in: {}", failed.join(", "));
    1
}

/// Runs one part, and gives the exit code of the program.
pub fn run(part: String) -> i32 {
    // The second window of a part works in the folder of the first.
    let given = std::env::args()
        .find_map(|argument| argument.strip_prefix(locks::FOLDER).map(PathBuf::from));
    let is_first = given.is_none();
    let own = || std::env::temp_dir().join(format!("lanjut-smoke-{}", std::process::id()));
    let folder = given.unwrap_or_else(own);
    // A run that was stopped leaves its folder, and Windows gives the number of
    // its process again.
    if is_first && folder.exists() {
        remove(&folder);
    }
    let store = match Store::open(&folder) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("smoke test failed: {error}");
            return 1;
        }
    };
    let done = part.clone();
    let result = Rc::new(Cell::new(Err("the app stopped early".to_string())));
    let outcome = result.clone();
    let data = folder.clone();
    gpui_platform::application()
        .with_assets(crate::icons::Assets)
        .run(move |cx| {
            init(cx);
            if let Some(id) = language() {
                lanjut_core::words::set_language(&id);
            }
            let workspace = Rc::new(Cell::new(None));
            let slot = workspace.clone();
            let window = cx.open_window(crate::placement::options(None, cx), move |window, cx| {
                let workspace = cx.new(|cx| Workspace::new(store, window, cx));
                slot.set(Some(workspace.clone()));
                cx.new(|cx| Root::new(workspace, window, cx).font(crate::theme::window_font()))
            });
            let late = outcome.clone();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(TIMEOUT).await;
                late.set(Err("it took too long".into()));
                cx.update(|cx| cx.quit());
            })
            .detach();
            cx.spawn(async move |cx| {
                let done = start(window, workspace, data, pictures_folder(), &part, cx).await;
                outcome.set(done);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    if is_first {
        remove(&folder);
    }
    match result.replace(Ok(())) {
        Ok(()) => {
            println!("{done} passed");
            0
        }
        Err(error) => {
            eprintln!("{done} failed: {error}");
            1
        }
    }
}
