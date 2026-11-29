//! SPEC §5 (the composer's rules) and §2's avatar.

/// Why the To field is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToError {
    /// "Add a recipient".
    Required,
    /// "Not an email address: <entry>".
    Invalid(String),
}

impl std::fmt::Display for ToError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToError::Required => write!(f, "Add a recipient"),
            ToError::Invalid(e) => write!(f, "Not an email address: {e}"),
        }
    }
}

/// A composer address entry split into (display name, address).
pub fn parse_entry(entry: &str) -> Option<(Option<String>, String)> {
    let e = entry.trim();
    if let Some(inner) = e.strip_suffix('>') {
        let open = inner.rfind('<')?;
        let name = inner[..open].trim();
        let name = name.strip_prefix('"').and_then(|n| n.strip_suffix('"')).unwrap_or(name).trim();
        let addr = inner[open + 1..].trim();
        (!name.is_empty() && is_address(addr)).then(|| (Some(name.to_string()), addr.to_string()))
    } else {
        is_address(e).then(|| (None, e.to_string()))
    }
}

fn is_address(a: &str) -> bool {
    let Some((local, domain)) = a.split_once('@') else { return false };
    let bad = |c: char| c.is_whitespace() || c.is_control() || "<>()[],;:\"@\\".contains(c);
    !local.is_empty()
        && !local.chars().any(bad)
        && domain.contains('.')
        && !domain.chars().any(bad)
        && domain.split('.').all(|l| !l.is_empty())
}

/// The comma-separated entries that are not blank.
pub fn entries(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').map(str::trim).filter(|e| !e.is_empty())
}

/// SPEC §5: at least one entry, each `name <local@domain>` or
/// `local@domain` with a dot in the domain. Blank entries between commas
/// are ignored, so a trailing comma while typing is not an error.
pub fn validate_to(s: &str) -> Result<(), ToError> {
    let mut any = false;
    for e in entries(s) {
        any = true;
        if parse_entry(e).is_none() {
            return Err(ToError::Invalid(e.to_string()));
        }
    }
    if any { Ok(()) } else { Err(ToError::Required) }
}

/// SPEC §2's avatar text: the first letters of the first two words of the
/// name, else of the address's local part, upper-cased.
pub fn initials(name: &str, addr: &str) -> String {
    let mut w = crate::words(name);
    if w.is_empty() {
        let local = addr.split('@').next().unwrap_or(addr);
        w = crate::words(local);
        if w.is_empty() {
            w = crate::words(addr);
        }
    }
    w.iter().take(2).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()
}

/// SPEC §2's avatar hue: `crc32(lowercased address) mod 360`.
pub fn avatar_hue(addr: &str) -> u32 {
    crc32fast::hash(addr.to_lowercase().as_bytes()) % 360
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_rules() {
        assert_eq!(validate_to(""), Err(ToError::Required));
        assert_eq!(validate_to(" , "), Err(ToError::Required));
        assert_eq!(validate_to("nia@example.org"), Ok(()));
        assert_eq!(validate_to("Nia Example <nia@example.org>, b@c.net,"), Ok(()));
        assert_eq!(validate_to("\"Okafor, Ada\" <ada@example.com>").is_err(), true); // comma splits
        assert_eq!(validate_to("nia@example"), Err(ToError::Invalid("nia@example".into())));
        assert_eq!(validate_to("a@b.c, bob"), Err(ToError::Invalid("bob".into())));
        assert_eq!(validate_to("<a@b.c>"), Err(ToError::Invalid("<a@b.c>".into())));
        assert_eq!(validate_to("a b@c.d"), Err(ToError::Invalid("a b@c.d".into())));
        assert_eq!(validate_to("a@.c"), Err(ToError::Invalid("a@.c".into())));
        assert_eq!(validate_to("Þórður <thordur@example.net>"), Ok(()));
    }

    #[test]
    fn avatar() {
        assert_eq!(initials("Ada Okafor", "ada@example.com"), "AO");
        assert_eq!(initials("Þórður Jónsson Smith", "x@y.z"), "ÞJ");
        assert_eq!(initials("", "nia.example@example.org"), "NE");
        assert_eq!(initials("", "billing@example.org"), "B");
        assert_eq!(avatar_hue("ADA@example.com"), avatar_hue("ada@example.com"));
        assert_eq!(avatar_hue("a"), crc32fast::hash(b"a") % 360);
    }
}
