//! The mail app (SPEC.md) on Qt Bridge: Rust objects, the qt entry's QML.

mod fit;
mod images;
mod mail;
mod text;

use std::path::PathBuf;

use qtbridge::{QApp, qresource};

/// The QML, its qmldir and the two catalogues, compiled by rcc in build.rs.
static RESOURCES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox.rcc"));

fn main() {
    let Some(dir) = std::env::var_os("MAIL_STORE").map(PathBuf::from) else {
        eprintln!("set MAIL_STORE to the corpus directory");
        std::process::exit(1);
    };
    match mailstore::Store::open(&dir) {
        Ok(store) => *mail::LOADED.lock().unwrap() = Some((store, dir)),
        Err(e) => {
            eprintln!("could not open the store {}: {e}", dir.display());
            std::process::exit(1);
        }
    }
    // Qt Bridge has no style API; the qt entry calls QQuickStyle::setStyle("Basic").
    // SAFETY: nothing else runs yet, so no other thread reads the environment.
    unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic") };
    let mut app = QApp::new();
    assert!(qresource::register_bytes(RESOURCES), "could not register the QML resources");
    let code = app
        .application_name("inbox")
        .register::<mail::Mail>()
        .load_qml_from_file("qrc:/inbox/Main.qml")
        .run();
    std::process::exit(code);
}
