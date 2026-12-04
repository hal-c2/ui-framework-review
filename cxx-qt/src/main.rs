//! inbox-cxx-qt: the mail app of SPEC.md in Rust, CXX-Qt 0.10 and Qt Quick.
//! The store is named by MAIL_STORE, never by an argument (SPEC §1).

mod bridge;
mod fit;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString};

fn main() {
    let mut app = QGuiApplication::new();
    app.pin_mut().set_application_name(&QString::from("inbox"));
    let Some(dir) = std::env::var_os("MAIL_STORE").filter(|d| !d.is_empty()) else {
        eprintln!("MAIL_STORE is not set");
        std::process::exit(1);
    };
    // The window shows first; the store is read on a thread and `Mail` takes it on the Qt
    // thread when it is read (bridge.rs, `Initialize for Mail`).
    bridge::read_store(dir.into());
    let mut engine = QQmlApplicationEngine::new();
    bridge::glue_init(engine.pin_mut());
    bridge::start_language();
    bridge::load_main(engine.pin_mut());
    std::process::exit(app.pin_mut().exec());
}
