"""Every character the web builds can be asked to draw: the decoded headers and text parts of each
message under the given stores, the app's own strings, and what intl's Japanese dates add to them.
Prints them once each, for fonts.mjs."""
import email
import email.policy
import pathlib
import sys

# DateFormat.MMMd / yMMMd / Hm in ja ("11月16日", "2026年11月16日 9:14") and the weekday and
# morning/afternoon names, none of which are in the ARB files.
chars = set('年月日時分秒火水木金土午前後')
for root in sys.argv[1:]:
    for path in pathlib.Path(root).rglob('*'):
        if path.suffix == '.arb':
            chars.update(path.read_text(encoding='utf-8'))
            continue
        if path.suffix != '.eml':
            continue
        msg = email.message_from_bytes(path.read_bytes(), policy=email.policy.default)
        for h in ('subject', 'from', 'to', 'cc'):
            chars.update(str(msg.get(h, '')))
        for part in msg.walk():
            if part.get_content_maintype() == 'text':
                try:
                    chars.update(part.get_content())
                except (LookupError, ValueError):
                    pass
            chars.update(part.get_filename() or '')
sys.stdout.write(''.join(sorted(c for c in chars if ord(c) >= 0x20)))
