# The characters the mail store and the Japanese catalogue can show, one per line by script.
import email, email.policy, glob, html, re, sys, unicodedata
store, ts, out = sys.argv[1:4]
chars = set()
def add(s):
    for c in s or "":
        if ord(c) > 0x7f: chars.add(c)
for path in glob.glob(store + "/*/*.eml"):
    m = email.message_from_binary_file(open(path, "rb"), policy=email.policy.default)
    for h in ("subject", "from", "to", "cc"):
        add(str(m.get(h, "")))
    for part in m.walk():
        if part.get_content_maintype() == "text":
            try: t = part.get_content()
            except Exception: continue
            add(html.unescape(t))
        fn = part.get_filename()
        add(fn)
add(open(ts, encoding="utf-8").read())
open(out, "w", encoding="utf-8").write("".join(sorted(chars)))
by = {}
for c in chars:
    n = unicodedata.name(c, "?").split()[0]
    by[n] = by.get(n, 0) + 1
print(len(chars), sorted(by.items(), key=lambda x: -x[1])[:20])
