//! The mail app of SPEC.md with its logic in Rust. The view is QML in
//! Ljós's dialect (`qml/`), compiled ahead of time by `build.rs`; what it
//! shows and what it changes are the native types of the `Inbox` module:
//! `Store` (the store, the list's model, the open message, the composer's
//! state) and the singletons `Mail`, `View`, `Compose` and `Icons`.
//! Threads (loading the store, fetching remote images) reach the UI only
//! through the application's `UiHandle`.

pub mod check;
pub mod format;
pub mod icons;
pub mod model;
pub mod records;
pub mod save;
pub mod shown;
pub mod singletons;
pub mod store;

use std::cell::{Cell, RefCell};

use ljos::prelude::*;
use ljos::{ObjectId, UiHandle};

/// What a thread hands the UI.
pub enum Msg {
    /// How many messages the store has, while it loads.
    Counted(usize),
    Loaded(Result<mailstore::Store, String>),
    /// The remote images of message `file` that loaded, as data: URLs.
    Images { file: String, got: Vec<(String, String)> },
}

thread_local! {
    static HANDLE: RefCell<Option<UiHandle<Msg>>> = const { RefCell::new(None) };
    static STORE: Cell<Option<ObjectId>> = const { Cell::new(None) };
}

/// The handle threads send through; without one (a test) the store loads
/// on the UI thread.
pub fn set_handle(h: UiHandle<Msg>) {
    HANDLE.with(|c| *c.borrow_mut() = Some(h));
}

pub(crate) fn handle() -> Option<UiHandle<Msg>> {
    HANDLE.with(|c| c.borrow().clone())
}

pub(crate) fn set_store(id: ObjectId) {
    STORE.with(|c| c.set(Some(id)));
}

/// The window's `Store`, once it is complete: what a test drives.
pub fn store_object() -> Option<ObjectId> {
    STORE.with(Cell::get)
}

/// A message from a thread, to the window's `Store`.
pub fn on_message(engine: &Engine, msg: Msg) {
    let Some(id) = STORE.with(Cell::get) else { return };
    if let Err(e) = store::message(engine, id, msg) {
        engine.warn(format!("Store: {e}"));
    }
}

const JA: &str = include_str!("../i18n/ja.po");

/// The `Inbox` module and the Japanese catalogue.
pub fn register(engine: &Engine) {
    engine.register_module(ljos::module!("Inbox" 1.0 => [store::Store, records::Records, records::Paragraphs]));
    let v = Version::new(1, 0);
    engine.register_singleton::<singletons::Mail>("Inbox", v);
    engine.register_singleton::<singletons::View>("Inbox", v);
    engine.register_singleton::<singletons::Compose>("Inbox", v);
    engine.register_singleton::<singletons::Icons>("Inbox", v);
    match ljos_i18n::po::PoFile::parse(JA) {
        Ok(po) => engine.install_catalog(Box::new(po.catalog("ja.po"))),
        Err(e) => engine.warn(format!("ja.po: {e}")),
    }
}

/// The application: its module, its compiled QML, the window.
pub fn app() -> ljos::App {
    ljos::App::new("Inbox")
        .size(1280.0, 800.0)
        .register(register)
        .source(ljos::include_qml!("qml.pack"))
        .compiled(ljos::include_compiled!("qml.rs"))
        .root("Main")
}
