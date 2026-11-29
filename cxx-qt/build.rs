//! Compiles the QML module `Inbox` (qmlcachegen runs on every file) and the
//! two translation catalogues.

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};
use std::path::PathBuf;
use std::process::Command;

const QML: &[&str] = &[
    "Main", "Icon", "IconButton", "TopBar", "SideBar", "ConversationList", "ConversationRow", "Marked",
    "MessageView", "MessageHeader", "EarlierMessage", "PlainText", "AttachmentStrip", "ImagePreview", "Composer",
    "SettingsDialog",
];

fn main() {
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let lrelease = std::env::var("LRELEASE").unwrap_or_else(|_| "/usr/lib/qt6/bin/lrelease".into());
    for lang in ["en", "ja"] {
        let ts = format!("translations/inbox_{lang}.ts");
        println!("cargo:rerun-if-changed={ts}");
        let status = Command::new(&lrelease)
            .args(["-silent", &ts, "-qm"])
            .arg(out.join(format!("inbox_{lang}.qm")))
            .status()
            .expect("run lrelease");
        assert!(status.success(), "lrelease {ts}");
    }
    let mut files = vec![QmlFile::from("qml/Theme.qml").singleton(true)];
    files.extend(QML.iter().map(|n| QmlFile::from(format!("qml/{n}.qml"))));
    // SAFETY: the callback only adds an include directory.
    unsafe {
        CxxQtBuilder::new_qml_module(QmlModule::new("Inbox").qml_files(files))
            .qt_module("Quick")
            .qt_module("QuickControls2")
            .qt_module("Svg")
            .files(["src/bridge.rs"])
            .cpp_file("cpp/glue.cpp")
            .cc_builder(|cc| {
                cc.include("cpp");
            })
            .build();
    }
    println!("cargo:rerun-if-changed=cpp/glue.cpp");
    println!("cargo:rerun-if-changed=cpp/glue.h");
}
