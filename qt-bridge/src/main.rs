mod avatar;
mod inbox;
mod logic;

use qtbridge::{QApp, qresource};

static RESOURCES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox.rcc"));

fn main() {
    let Some(dir) = logic::find_data() else {
        eprintln!("issues.json not found: pass the data directory or set INBOX_DATA");
        std::process::exit(1);
    };
    match logic::Inbox::load(&dir.join("issues.json")) {
        Ok(records) => *inbox::LOADED.lock().unwrap() = Some((records, dir.join("avatars"))),
        Err(e) => {
            eprintln!("could not read issues.json: {e}");
            std::process::exit(1);
        }
    }
    // Qt Bridge has no style API; the Qt entry calls QQuickStyle::setStyle("Basic").
    // SAFETY: nothing else runs yet, so no other thread reads the environment.
    unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic") };
    let mut app = QApp::new();
    assert!(qresource::register_bytes(RESOURCES), "could not register the QML resources");
    let code = app
        .application_name("inbox")
        .register::<inbox::Inbox>()
        .load_qml_from_file("qrc:/inbox/Main.qml")
        .run();
    std::process::exit(code);
}
