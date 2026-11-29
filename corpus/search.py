#!/usr/bin/env python3
"""The mail store as SPEC §1, §3 and §4 define it: the reference every entry must agree with.

  search.py <store> [--folder Inbox] "<query>" [--top N]   the ranked conversations
  search.py <store> --summary                              folders, unread counts, conversations
  search.py <store> --cases small|large                    writes that store's cases into search-cases.json

Stdlib only, like generate.py. It reads the .eml files with the standard
library's own MIME parser, so it is also a check that the corpus parses.
"""
import argparse
import email
import hashlib
import json
import re
import sys
from datetime import timezone
from email import policy
from email.utils import getaddresses, parsedate_to_datetime
from html.parser import HTMLParser
from pathlib import Path

FOLDERS = ["Inbox", "Sent", "Archive", "Drafts"]
WEIGHT = {"subject": 4, "sender": 2, "body": 1}
# A word is a maximal run of Unicode letters and digits (\w without the underscore).
WORD = re.compile(r"[^\W_]+")
# Han, Hiragana, Katakana (with the prolonged sound mark) and their halfwidth forms.
CJK = re.compile(r"^[぀-ヿ㐀-䶿一-鿿豈-﫿ｦ-ﾟ]+$")
PREFIX = re.compile(r"^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+", re.I)


def words(text):
    return [m.group(0).lower() for m in WORD.finditer(text)]


def spans(text):
    return [(m.start(), m.end(), m.group(0).lower()) for m in WORD.finditer(text)]


class _Text(HTMLParser):
    SKIP = {"head", "style", "script", "template", "noscript", "title"}
    BLOCK = {"p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr", "td", "th"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out, self.skip = [], 0

    def handle_starttag(self, tag, attrs):
        if tag in self.SKIP:
            self.skip += 1
        self.out.append("\n" if tag in self.BLOCK else " ")

    def handle_endtag(self, tag):
        if tag in self.SKIP and self.skip:
            self.skip -= 1
        self.out.append("\n" if tag in self.BLOCK else " ")

    def handle_data(self, data):
        if not self.skip:
            self.out.append(data)


def html_text(html):
    p = _Text()
    p.feed(html)
    p.close()
    lines = [" ".join(l.split()) for l in "".join(p.out).splitlines()]
    return "\n".join(l for l in lines if l)


def is_attachment(part):
    return part.get_content_disposition() == "attachment"


def body_text(msg):
    plain = html = None
    for part in msg.walk():
        if part.is_multipart() or is_attachment(part):
            continue
        ct = part.get_content_type()
        if ct == "text/plain" and plain is None:
            plain = part.get_content()
        elif ct == "text/html" and html is None:
            html = part.get_content()
    if plain is not None:
        return plain.replace("\r\n", "\n")
    return html_text(html) if html is not None else ""


def snippet(text):
    keep = [l for l in text.splitlines() if not l.lstrip().startswith(">") and not re.match(r"^On .* wrote:$", l.strip())]
    return " ".join(" ".join(keep).split())[:140]


def attachments(msg):
    out = []
    for part in msg.walk():
        if not part.is_multipart() and is_attachment(part):
            out.append({"name": part.get_filename(), "type": part.get_content_type(),
                        "size": len(part.get_payload(decode=True))})
    return out


class Message:
    def __init__(self, folder, path, raw, flags):
        msg = email.message_from_bytes(raw, policy=policy.default)
        self.folder, self.file, self.flags = folder, f"{folder}/{path.name}", flags
        self.mid = msg["Message-ID"].strip()
        refs = (msg["References"] or "").split()
        irt = (msg["In-Reply-To"] or "").strip()
        self.root = refs[0] if refs else (irt or self.mid)
        self.subject = str(msg["Subject"] or "")
        name, addr = getaddresses([str(msg["From"])])[0]
        self.sender_name, self.sender_addr = name, addr
        self.date = parsedate_to_datetime(str(msg["Date"])).astimezone(timezone.utc)
        self.text = body_text(msg)
        self.attachments = attachments(msg)
        self.fields = {"subject": words(self.subject), "sender": words(f"{name} {addr}"), "body": words(self.text)}

    @property
    def seen(self):
        return "seen" in self.flags

    @property
    def flagged(self):
        return "flagged" in self.flags


def load(store):
    store = Path(store)
    flags = json.loads((store / "flags.json").read_text())
    msgs = []
    for folder in FOLDERS:
        for path in sorted((store / folder).glob("*.eml")):
            msgs.append(Message(folder, path, path.read_bytes(), flags.get(f"{folder}/{path.name}", [])))
    return msgs


def matches(q, w, last):
    if CJK.match(q):
        return q in w
    return w.startswith(q) if last else w == q


def score(m, qwords):
    """The message's score, or None when some query word matches none of its fields."""
    total = 0
    for i, q in enumerate(qwords):
        last = i == len(qwords) - 1
        best = max((WEIGHT[f] for f, ws in m.fields.items() if any(matches(q, w, last) for w in ws)), default=0)
        if not best:
            return None
        total += best
    return total


def marks(text, qwords):
    """[start, end) ranges of `text` to highlight: the whole word, or the typed prefix of the last one."""
    out = []
    for start, end, w in spans(text):
        for i, q in enumerate(qwords):
            last = i == len(qwords) - 1
            if matches(q, w, last):
                if CJK.match(q):
                    k = w.index(q)
                    out.append([start + k, start + k + len(q)])
                else:
                    out.append([start, start + len(q)] if last else [start, end])
                break
    return out


def conversations(msgs, folder):
    """The folder's conversations, newest first, ties by conversation id (SPEC §3)."""
    by_root = {}
    for m in msgs:
        by_root.setdefault(m.root, []).append(m)
    rows = []
    for root, thread in by_root.items():
        here = [m for m in thread if m.folder == folder]
        if not here:
            continue
        newest = max(here, key=lambda m: (m.date, m.mid))
        rows.append({"id": root, "thread": thread, "here": here, "newest": newest})
    rows.sort(key=lambda r: r["id"])
    rows.sort(key=lambda r: r["newest"].date, reverse=True)
    return rows


def search(msgs, folder, query):
    rows = conversations(msgs, folder)
    q = words(query)
    if not q:
        return rows, q
    hits = []
    for r in rows:
        scored = [(score(m, q), m) for m in r["here"]]
        scored = [(s, m) for s, m in scored if s is not None]
        if scored:
            hits.append({**r, "score": max(s for s, _ in scored)})
    # sorted() is stable, so equal scores keep the newest-first order.
    hits.sort(key=lambda r: -r["score"])
    return hits, q


def row(r, q):
    m = r["newest"]
    sender = m.sender_name or m.sender_addr
    subject = PREFIX.sub("", m.subject)
    out = {"conversation": r["id"], "file": m.file, "sender": sender, "subject": subject,
           "date": m.date.strftime("%Y-%m-%dT%H:%M:%SZ"), "count": len(r["thread"]),
           "unread": any(not x.seen for x in r["here"]), "starred": any(x.flagged for x in r["here"]),
           "attachment": any(x.attachments for x in r["thread"]), "snippet": snippet(m.text)}
    if "score" in r:
        out["score"] = r["score"]
    if q:
        out["subject_marks"] = marks(subject, q)
        out["sender_marks"] = marks(sender, q)
    return out


CASES = [
    ("Inbox", ""), ("Inbox", "q"), ("Inbox", "quarterly"), ("Inbox", "quarterly r"), ("Inbox", "quarterly report"),
    ("Inbox", "Quarterly REPORT"), ("Inbox", "report quarterly"), ("Inbox", "site"), ("Inbox", "site survey"),
    ("Inbox", "invoice"), ("Inbox", "budget review"), ("Inbox", "ada"), ("Inbox", "nia example"),
    ("Inbox", "fundur"), ("Inbox", "ÞÓRÐUR"), ("Inbox", "reikningur"), ("Inbox", "請求"), ("Inbox", "請求書"),
    ("Inbox", "打ち合わせ"), ("Inbox", "الفاتورة"), ("Inbox", "🎉"), ("Inbox", "zzz"), ("Inbox", "-- .."),
    ("Sent", ""), ("Sent", "thanks"), ("Archive", ""), ("Archive", "weekly digest"), ("Drafts", ""),
]


def case(msgs, folder, query, top=10):
    got, q = search(msgs, folder, query)
    return {"folder": folder, "query": query, "count": len(got), "top": [row(r, q) for r in got[:top]]}


def summary(msgs):
    out = {}
    for f in FOLDERS:
        here = [m for m in msgs if m.folder == f]
        out[f] = {"messages": len(here), "unread": sum(1 for m in here if not m.seen),
                  "conversations": len(conversations(msgs, f))}
    return out


def store_digest(store):
    h = hashlib.sha256()
    for p in sorted(Path(store).rglob("*")):
        if p.is_file():
            h.update(str(p.relative_to(store)).encode() + b"\0" + hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("store")
    ap.add_argument("query", nargs="?", default="")
    ap.add_argument("--folder", default="Inbox", choices=FOLDERS)
    ap.add_argument("--top", type=int, default=10)
    ap.add_argument("--summary", action="store_true")
    ap.add_argument("--cases", choices=["small", "large"], help="the set <store> holds")
    args = ap.parse_args()
    msgs = load(args.store)
    if args.summary:
        print(json.dumps(summary(msgs), indent=1))
        return
    if args.cases:
        out = Path(__file__).resolve().parent / "search-cases.json"
        cases = [case(msgs, f, q) for f, q in CASES]
        doc = json.loads(out.read_text()) if out.is_file() else {}
        doc[args.cases] = {"store_digest": store_digest(args.store), "summary": summary(msgs), "cases": cases}
        out.write_text(json.dumps(dict(sorted(doc.items())), ensure_ascii=False, indent=1) + "\n")
        for c in cases:
            print(f"{c['count']:6d}  {c['folder']:8s} {c['query']!r}")
        return
    c = case(msgs, args.folder, args.query, args.top)
    print(f"{c['count']} conversations")
    for t in c["top"]:
        print(f"  {t.get('score', ''):>3}  {t['date'][:10]}  {t['sender'][:24]:24s} {t['subject']}  ({t['count']})  {t.get('subject_marks', '')}")


if __name__ == "__main__":
    sys.exit(main())
