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
    // Qt Bridge has no style API; the qt entry calls QQuickStyle::setStyle("Basic").
    // SAFETY: no other thread runs yet, so none reads the environment. The store's reader
    // starts below, after this.
    unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic") };
    // The window shows first; the store is read on a thread and `Mail` takes it on the Qt
    // thread once the window has drawn (mail.rs, `Mail::start`).
    mail::read_store(dir);
    let mut app = QApp::new();
    assert!(qresource::register_bytes(RESOURCES), "could not register the QML resources");
    let code = app
        .application_name("inbox")
        .register::<mail::Mail>()
        .load_qml_from_file("qrc:/inbox/Main.qml")
        .run();
    std::process::exit(code);
}
