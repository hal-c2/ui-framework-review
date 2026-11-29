use slint::ComponentHandle;

fn main() {
    let dir = std::env::var("MAIL_STORE").unwrap_or_else(|_| "corpus/small".into());
    let store = mail::store::Store::open_dir(std::path::Path::new(&dir));
    let drafts = std::env::var("MAIL_DRAFTS_DIR").map(Into::into).unwrap_or_else(|_| std::path::Path::new(&dir).join("Drafts"));
    let ui = mail::app::start(store, mail::native::platform(drafts));
    ui.run().expect("the event loop runs");
}
