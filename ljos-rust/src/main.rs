//! `inbox-ljos-rust`: the window, from MAIL_STORE, MAIL_DRAFTS_DIR and
//! MAIL_SAVE_DIR (SPEC §1). `--search-check` prints the search's answers
//! to SPEC §4's cases and exits; `--headless` runs with no display.

use inbox_ljos_rust::{Msg, app, check, on_message, set_handle};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(store) = std::env::var_os("MAIL_STORE").filter(|v| !v.is_empty()) else {
        anyhow::bail!("MAIL_STORE is not set");
    };
    if args.iter().any(|a| a == "--search-check") {
        let s = mailstore::Store::open(store.as_ref())?;
        for line in check::lines(&s) {
            println!("{line}");
        }
        return Ok(());
    }
    let app = app().on_message(|engine, msg: Msg| on_message(engine, msg));
    let setup = |setup: &mut ljos::Setup<'_, Msg>| {
        set_handle(setup.handle());
        setup
            .engine()
            .create_from_url("Main", None, Vec::new())
            .map_err(|e| -> ljos::SetupError { e.to_string().into() })
    };
    if args.iter().any(|a| a == "--headless") {
        app.run_headless_with(setup)?;
    } else {
        app.run_with(setup)?;
    }
    Ok(())
}
