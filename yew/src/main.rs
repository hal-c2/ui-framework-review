mod app;
mod detail;
mod i18n;
mod list;
mod model;
mod state;

fn main() {
    yew::Renderer::<app::App>::new().render();
}
