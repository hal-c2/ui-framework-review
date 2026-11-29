//! inbox-cxx-qt: the mail app of SPEC.md in Rust, CXX-Qt 0.10 and Qt Quick.
//! The store is named by MAIL_STORE, never by an argument (SPEC §1).

mod bridge;
mod fit;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString};
use std::sync::RwLock;

fn main() {
    let mut app = QGuiApplication::new();
    app.pin_mut().set_application_name(&QString::from("inbox"));
    let Some(dir) = std::env::var_os("MAIL_STORE").filter(|d| !d.is_empty()) else {
        eprintln!("MAIL_STORE is not set");
        std::process::exit(1);
    };
    match mailstore::Store::open(std::path::Path::new(&dir)) {
        Ok(store) => {
            let _ = bridge::STORE.set(RwLock::new(store));
        }
        Err(e) => {
            eprintln!("{}: {e}", dir.to_string_lossy());
            std::process::exit(1);
        }
    }
    let mut engine = QQmlApplicationEngine::new();
    bridge::glue_init(engine.pin_mut());
    bridge::start_language();
    bridge::load_main(engine.pin_mut());
    std::process::exit(app.pin_mut().exec());
}
