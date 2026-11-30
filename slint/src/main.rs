use slint::ComponentHandle;

fn main() {
    let dir = std::env::var("MAIL_STORE").unwrap_or_else(|_| "corpus/small".into());
    let drafts = std::env::var("MAIL_DRAFTS_DIR").map(Into::into).unwrap_or_else(|_| std::path::Path::new(&dir).join("Drafts"));
    // The window shows first; the store is read on a thread and handed to the event loop, as
    // Slint's docs recommend for work off the UI thread (`slint::invoke_from_event_loop`).
    let ui = mail::app::start(mail::store::Store::empty(), mail::native::platform(drafts));
    std::thread::spawn(move || {
        let store = mail::store::Store::open_dir(std::path::Path::new(&dir));
        let _ = slint::invoke_from_event_loop(move || mail::app::set_store(store));
    });
    ui.run().expect("the event loop runs");
}
