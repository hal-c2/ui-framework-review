fn main() {
    // Bundled translations: lang/<locale>/LC_MESSAGES/<crate name>.po is compiled into
    // the binary, so a Japanese user needs no gettext and no files next to it.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_bundled_translations("lang");
    slint_build::compile_with_config("ui/main.slint", config).unwrap();
}
