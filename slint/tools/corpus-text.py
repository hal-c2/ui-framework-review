import email, email.policy, pathlib, sys
out = set()
for p in pathlib.Path(sys.argv[1]).glob("*/*.eml"):
    m = email.message_from_bytes(p.read_bytes(), policy=email.policy.default)
    for h in ("Subject", "From", "To", "Cc"):
        out.update(str(m.get(h, "")))
    for part in m.walk():
        if part.get_content_maintype() == "text":
            try: out.update(part.get_content())
            except Exception: pass
        fn = part.get_filename()
        if fn: out.update(fn)
print("".join(sorted(c for c in out if ord(c) > 0x7f)))
