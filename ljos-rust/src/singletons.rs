//! The pure functions the views call, as native singletons of `Inbox`:
//! formatting, the avatar, the composer's checks and the icons. They hold
//! no state; what changes lives in `Store`.

use ljos::prelude::*;

use crate::format;

/// The folders and the avatar.
#[derive(Debug, QmlObject)]
#[qml(module = "Inbox", name = "Mail", uncreatable)]
#[qml_singleton]
pub struct Mail {
    #[qml(constant, readonly)]
    pub folders: Vec<String>,
}

impl Default for Mail {
    fn default() -> Self {
        Mail { folders: mailstore::FOLDERS.iter().map(|f| f.to_string()).collect() }
    }
}

#[qml_impl]
impl Mail {
    #[qml(invokable)]
    fn avatar_color(_cx: &Cx, addr: String) -> String {
        format::avatar_color(&addr)
    }

    #[qml(invokable)]
    fn initials(_cx: &Cx, name: String, addr: String) -> String {
        mailstore::initials(&name, &addr)
    }
}

/// Dates, sizes and counts as the window writes them.
#[derive(Debug, QmlObject)]
#[qml(module = "Inbox", name = "View", uncreatable)]
#[qml_singleton]
pub struct View {
    /// The author's HTML sheet: white paper in both themes (SPEC §6).
    #[qml(constant, readonly)]
    pub sheet_paper: String,
    #[qml(constant, readonly)]
    pub sheet_ink: String,
    #[qml(constant, readonly)]
    pub sheet_link: String,
}

impl Default for View {
    fn default() -> Self {
        View { sheet_paper: "#ffffff".into(), sheet_ink: "#1f2328".into(), sheet_link: "#0b57d0".into() }
    }
}

#[qml_impl]
impl View {
    #[qml(invokable)]
    fn row_date(_cx: &Cx, ms: f64, lang: String) -> String {
        format::row_date(ms as i64, &lang)
    }

    #[qml(invokable)]
    fn long_date(_cx: &Cx, ms: f64, lang: String) -> String {
        format::long_date(ms as i64, &lang)
    }

    #[qml(invokable)]
    fn size_text(_cx: &Cx, n: f64) -> String {
        format::size_text(n)
    }

    #[qml(invokable)]
    fn type_text(_cx: &Cx, mime: String) -> String {
        format::type_text(&mime)
    }

    #[qml(invokable)]
    fn count(_cx: &Cx, n: f64) -> String {
        format::grouped(n)
    }
}

/// SPEC §5's checks, as the composer shows them while it is typed in.
#[derive(Debug, QmlObject)]
#[qml(module = "Inbox", name = "Compose", uncreatable)]
#[qml_singleton]
pub struct Compose {
    #[qml(constant, readonly)]
    pub max_body: i32,
    #[qml(constant, readonly)]
    pub max_subject: i32,
}

impl Default for Compose {
    fn default() -> Self {
        Compose { max_body: mailstore::BODY_MAX as i32, max_subject: mailstore::SUBJECT_MAX as i32 }
    }
}

/// What is wrong with a draft's To: "" when nothing, else "required" or
/// "address".
pub fn to_problem(to: &str) -> &'static str {
    match mailstore::validate_to(to) {
        Ok(()) => "",
        Err(mailstore::ToError::Required) => "required",
        Err(mailstore::ToError::Invalid(_)) => "address",
    }
}

/// Cc may be empty; else each entry is an address.
pub fn cc_problem(cc: &str) -> &'static str {
    if cc.trim().is_empty() || mailstore::validate_to(cc).is_ok() { "" } else { "address" }
}

/// SPEC §5 counts characters, not bytes.
pub fn subject_problem(subject: &str) -> &'static str {
    if subject.chars().count() > mailstore::SUBJECT_MAX { "long" } else { "" }
}

pub fn body_problem(body: &str) -> &'static str {
    if body.chars().count() > mailstore::BODY_MAX { "long" } else { "" }
}

/// The first entry of `list` that is not an address, as typed.
pub fn first_bad(list: &str) -> String {
    match mailstore::validate_to(list) {
        Err(mailstore::ToError::Invalid(e)) => e,
        _ => String::new(),
    }
}

#[qml_impl]
impl Compose {
    /// Each field's problem, "" when there is none.
    #[qml(invokable)]
    fn to_problem(_cx: &Cx, to: String) -> String {
        to_problem(&to).to_string()
    }

    #[qml(invokable)]
    fn cc_problem(_cx: &Cx, cc: String) -> String {
        cc_problem(&cc).to_string()
    }

    #[qml(invokable)]
    fn subject_problem(_cx: &Cx, subject: String) -> String {
        subject_problem(&subject).to_string()
    }

    #[qml(invokable)]
    fn body_problem(_cx: &Cx, body: String) -> String {
        body_problem(&body).to_string()
    }

    #[qml(invokable)]
    fn first_bad(_cx: &Cx, list: String) -> String {
        first_bad(&list)
    }
}

/// The icon set's paths.
#[derive(Debug, Default, QmlObject)]
#[qml(module = "Inbox", name = "Icons", uncreatable)]
#[qml_singleton]
pub struct Icons {}

#[qml_impl]
impl Icons {
    #[qml(invokable)]
    fn path(_cx: &Cx, name: String) -> String {
        crate::icons::path(&name).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_composer_refuses_what_spec_5_refuses() {
        assert_eq!(to_problem(""), "required");
        assert_eq!(to_problem("nia@example, "), "address");
        assert_eq!(cc_problem("bad"), "address");
        assert_eq!(cc_problem(" "), "");
        assert_eq!(subject_problem(&"x".repeat(201)), "long");
        assert_eq!(to_problem("Nia <nia@example.org>,"), "");
        assert_eq!(subject_problem(&"é".repeat(200)), "");
        assert_eq!(body_problem(&"ü".repeat(100_000)), "");
        assert_eq!(first_bad("a@b.co, nope , c@d.co"), "nope");
        assert_eq!(first_bad("a@b.co"), "");
    }
}
