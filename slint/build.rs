fn main() {
    // A canvas on the web has no system fonts, so the web build embeds its own (ui/web.slint).
    let web = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_bundled_translations("lang");
    slint_build::compile_with_config(if web { "ui/web.slint" } else { "ui/app.slint" }, config).unwrap();
}
