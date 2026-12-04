#!/usr/bin/env python3
"""Writes lang/{en,ja}/LC_MESSAGES/mail.po from the @tr strings in ui/*.slint.

Slint's context for a string is the component (or global) it is written in, so the
catalogue is generated from the sources rather than kept by hand.
Run from slint/: python3 tools/po.py"""
import pathlib, re, sys

JA = {
    "Mail": "メール", "Inbox": "受信トレイ", "Sent": "送信済み", "Archive": "アーカイブ", "Drafts": "下書き",
    "Search mail": "メールを検索", "Newest first": "新しい順", "Best match": "関連度順",
    "No conversations match": "一致する会話はありません", "Select a conversation": "会話を選択してください",
    "Reply": "返信", "Star": "スター", "Unstar": "スターを外す", "Mark unread": "未読にする",
    "HTML": "HTML", "Plain": "テキスト", "Remote images are blocked": "リモート画像はブロックされています",
    "Load images": "画像を表示", "To": "宛先", "Cc": "Cc", "+ {0} more": "他 {0} 件", "Open": "開く", "Save": "保存",
    "Subject": "件名", "Message": "本文", "On {0}, {1} wrote:": "{0}、{1} さんが書きました:",
    "Save draft": "下書きを保存", "Discard": "破棄", "Add a recipient": "宛先を入力してください",
    "Not an email address: {0}": "メールアドレスではありません: {0}", "At most 200 characters": "200 文字以内で入力してください",
    "At most 100,000 characters": "100,000 文字以内で入力してください",
    "Settings": "設定", "Language": "言語", "Theme": "テーマ", "Light": "ライト", "Dark": "ダーク", "System": "システム",
    "Reduce motion": "動きを減らす", "Close": "閉じる",
    # Not in SPEC §6's table: accessible names and the list's labels.
    "Unread": "未読", "Has attachments": "添付ファイルあり", "Starred": "スター付き", "Conversations": "会話",
    "Image preview": "画像のプレビュー", "Folders": "フォルダ", "Theme switch": "テーマの切り替え",
    "Earlier message": "以前のメッセージ", "Attachments": "添付ファイル",
    # Not in SPEC §6's table: the web build's storage and store failures.
    "Could not save the draft": "下書きを保存できませんでした", "Could not read the mail": "メールを読めませんでした",
}
PLURAL_JA = {"{0} conversation": "{0} 件の会話"}

tr = re.compile(r'@tr\(\s*"((?:[^"\\]|\\.)*)"(?:\s*\|\s*"((?:[^"\\]|\\.)*)"\s*%)?')
head = re.compile(r'^(?:export\s+)?(?:component|global)\s+([A-Za-z_][\w-]*)')
entries = {}
for f in sorted(pathlib.Path("ui").glob("*.slint")):
    ctx = None
    for line in f.read_text().splitlines():
        m = head.match(line)
        if m:
            ctx = m.group(1)
        for t in tr.finditer(line):
            entries.setdefault((ctx, t.group(1)), t.group(2))

def q(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'

missing = []
for lang in ("en", "ja"):
    out = ['msgid ""', 'msgstr ""', q("Content-Type: text/plain; charset=UTF-8\\n").replace('\\\\n', '\\n'),
           q(f"Language: {lang}\\n").replace('\\\\n', '\\n'),
           q(("Plural-Forms: nplurals=1; plural=0;\\n" if lang == "ja" else "Plural-Forms: nplurals=2; plural=(n != 1);\\n")).replace('\\\\n', '\\n'), ""]
    for (ctx, msgid), plural in sorted(entries.items(), key=lambda e: (e[0][0] or "", e[0][1])):
        out.append(f"msgctxt {q(ctx)}")
        out.append(f"msgid {q(msgid)}")
        if plural is not None:
            out.append(f"msgid_plural {q(plural)}")
            if lang == "ja":
                out.append(f"msgstr[0] {q(PLURAL_JA.get(msgid, ''))}")
            else:
                out += [f"msgstr[0] {q(msgid)}", f"msgstr[1] {q(plural)}"]
        else:
            if lang == "ja" and msgid not in JA:
                missing.append(msgid)
            out.append(f"msgstr {q(JA.get(msgid, '') if lang == 'ja' else msgid)}")
        out.append("")
    p = pathlib.Path(f"lang/{lang}/LC_MESSAGES/mail.po")
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text("\n".join(out))
print(f"{len(entries)} strings")
if missing:
    sys.exit("no Japanese for: " + ", ".join(sorted(set(missing))))
