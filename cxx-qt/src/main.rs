mod logic;
mod inbox;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString};

fn main() {
    let mut app = QGuiApplication::new();
    app.pin_mut().set_application_name(&QString::from("inbox"));
    let Some(dir) = logic::find_data() else {
        eprintln!("issues.json not found: pass the data directory or set INBOX_DATA");
        std::process::exit(1);
    };
    match logic::Inbox::load(&dir.join("issues.json")) {
        Ok(records) => *inbox::LOADED.lock().unwrap() = Some(records),
        Err(e) => {
            eprintln!("could not read issues.json: {e}");
            std::process::exit(1);
        }
    }
    let mut engine = QQmlApplicationEngine::new();
    inbox::glue_init(engine.pin_mut(), &dir.to_string_lossy());
    inbox::start_language();
    inbox::load_main(engine.pin_mut());
    std::process::exit(app.pin_mut().exec());
}
