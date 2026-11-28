mod app;
mod detail;
mod i18n;
mod list;
mod model;
mod state;

fn main() {
    #[cfg(debug_assertions)]
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&i.to_string().into())));
    sycamore::render(app::App);
}
