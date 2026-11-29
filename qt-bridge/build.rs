//! The QML, its qmldir and the two catalogues go into one binary resource
//! that main() registers. lrelease and rcc are Qt's own tools, run here
//! because qtbridge has no build step for QML modules or translations.
use std::path::PathBuf;
use std::process::Command;

/// A host tool of the Qt that qmake (the one qtbridge builds against) names.
fn tool(var: &str, name: &str, dir_key: &str) -> String {
    println!("cargo::rerun-if-env-changed={var}");
    std::env::var(var).unwrap_or_else(|_| {
        let qmake = std::env::var("QMAKE").unwrap_or_else(|_| "qmake6".into());
        let out = Command::new(qmake).args(["-query", dir_key]).output().expect("qmake on PATH");
        format!("{}/{name}", String::from_utf8_lossy(&out.stdout).trim())
    })
}

fn run(cmd: &mut Command) {
    let ok = cmd.status();
    assert!(ok.is_ok_and(|s| s.success()), "failed: {cmd:?}");
}

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let mut qrc = String::from("<RCC><qresource prefix=\"/inbox\">\n");
    for lang in ["en", "ja"] {
        let ts = dir.join(format!("translations/inbox_{lang}.ts"));
        println!("cargo::rerun-if-changed={}", ts.display());
        // The engine loads i18n/qml_<Qt.uiLanguage>.qm from beside the main QML file.
        let qm = out.join(format!("qml_{lang}.qm"));
        run(Command::new(tool("LRELEASE", "lrelease", "QT_HOST_BINS")).arg("-silent").arg(&ts).arg("-qm").arg(&qm));
        qrc += &format!("  <file alias=\"i18n/qml_{lang}.qm\">{}</file>\n", qm.display());
    }
    println!("cargo::rerun-if-changed={}", dir.join("qml").display());
    let mut files: Vec<_> = std::fs::read_dir(dir.join("qml")).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for f in files {
        println!("cargo::rerun-if-changed={}", f.display());
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        qrc += &format!("  <file alias=\"{name}\">{}</file>\n", f.display());
    }
    qrc += "</qresource></RCC>\n";
    let qrc_path = out.join("inbox.qrc");
    std::fs::write(&qrc_path, qrc).unwrap();
    let rcc = tool("RCC", "rcc", "QT_HOST_LIBEXECS");
    run(Command::new(rcc).arg("-binary").arg(&qrc_path).arg("-o").arg(out.join("inbox.rcc")));
}
