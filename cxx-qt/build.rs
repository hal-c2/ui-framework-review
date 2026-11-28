use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // The catalogues: lrelease the .ts files into OUT_DIR; src/inbox.rs embeds them.
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let lrelease = std::env::var("LRELEASE").unwrap_or_else(|_| "/usr/lib/qt6/bin/lrelease".into());
    for lang in ["en", "ja"] {
        let ts = format!("translations/inbox_{lang}.ts");
        println!("cargo::rerun-if-changed={ts}");
        let ok = Command::new(&lrelease).arg("-silent").arg(&ts).arg("-qm").arg(out.join(format!("inbox_{lang}.qm"))).status();
        assert!(ok.is_ok_and(|s| s.success()), "lrelease failed for {ts}");
    }
    let files: Vec<QmlFile> = ["qml/Main.qml","qml/Chip.qml","qml/Conversation.qml","qml/DetailPane.qml","qml/EditForm.qml","qml/Field.qml","qml/Insights.qml","qml/IssueRow.qml","qml/ListPane.qml","qml/Panel.qml","qml/SettingsDialog.qml","qml/SideBar.qml","qml/TopBar.qml"]
        .into_iter()
        .map(QmlFile::from)
        .chain([QmlFile::from("qml/Theme.qml").singleton(true), QmlFile::from("qml/Fmt.qml").singleton(true)])
        .collect();
    unsafe {
        CxxQtBuilder::new_qml_module(QmlModule::new("Inbox").qml_files(files))
            .qt_module("Quick")
            .qt_module("QuickControls2")
            .files(["src/inbox.rs"])
            .cpp_file("cpp/glue.cpp")
            .cc_builder(|cc| {
                cc.include("cpp");
            })
            .build();
    }
}
