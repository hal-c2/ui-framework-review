#!/usr/bin/env python3
"""Refresh the .ts files (lupdate chokes on `pragma ComponentBehavior`, so it
reads copies without that line) and fill the Japanese from SPEC §6's table."""
import os, re, shutil, subprocess, sys, xml.etree.ElementTree as ET
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tmp = os.path.join(os.environ["TMPDIR"], "qt-lupdate")
shutil.rmtree(tmp, ignore_errors=True); os.makedirs(tmp)
for sub in ("qml", "src"):
    shutil.copytree(os.path.join(root, sub), os.path.join(tmp, sub))
for f in os.listdir(os.path.join(tmp, "qml")):
    p = os.path.join(tmp, "qml", f); s = open(p).read()
    open(p, "w").write(re.sub(r"^pragma ComponentBehavior.*\n", "", s, flags=re.M))
ts = [os.path.join(root, "translations", f"inbox_{l}.ts") for l in ("en", "ja")]
subprocess.run(["lupdate", "qml", "src", "-no-obsolete", "-ts", *ts], cwd=tmp, check=True)

JA = {"Inbox": "受信トレイ", "Assigned to me": "自分の担当", "Starred": "スター付き", "Closed": "クローズ済み",
 "Labels": "ラベル", "Search issues": "課題を検索", "Updated": "更新日", "Created": "作成日", "Priority": "優先度",
 "Title": "タイトル", "New issue": "新しい課題", "No issues match": "一致する課題はありません",
 "Select an issue": "課題を選択してください", "Conversation": "会話", "Edit": "編集", "Insights": "分析",
 "Open": "オープン", "Close issue": "課題をクローズ", "Reopen": "再オープン", "Tags": "タグ",
 "Assignee": "担当者", "Description": "説明", "Urgent": "緊急", "High": "高", "Normal": "中", "Low": "低",
 "Nobody": "未割り当て", "Save": "保存", "Cancel": "キャンセル", "Title is required": "タイトルは必須です",
 "At most 120 characters": "120 文字以内で入力してください", "Tags are lowercase words": "タグは半角小文字の単語にしてください",
 "At most 6 tags": "タグは 6 個までです", "At most 10 000 characters": "10,000 文字以内で入力してください",
 "Settings": "設定", "Language": "言語", "Theme": "テーマ", "Light": "ライト", "Dark": "ダーク", "System": "システム",
 "Reduce motion": "動きを減らす", "Close": "閉じる", "Created per week": "週ごとの作成数",
 "just now": "たった今", "1 issue": "1 件", "%1 issues": "%1 件", "%1/%2": "%1月%2日",
 "Sort": "並べ替え", "Issues": "課題"}
EN_PLURAL = {"%n day(s) ago": ("%n day ago", "%n days ago"), "%n hour(s) ago": ("%n hour ago", "%n hours ago")}
JA_PLURAL = {"%n day(s) ago": "%n 日前", "%n hour(s) ago": "%n 時間前"}

def fill(path, lang):
    tree = ET.parse(path)
    for msg in tree.iter("message"):
        src = msg.find("source").text
        tr = msg.find("translation")
        for a in ("type",): tr.attrib.pop(a, None)
        if msg.get("numerus") == "yes":
            for c in list(tr): tr.remove(c)
            forms = EN_PLURAL[src] if lang == "en" else (JA_PLURAL[src],)
            for f in forms: ET.SubElement(tr, "numerusform").text = f
        elif lang == "ja":
            if src not in JA: print("untranslated:", src); tr.set("type", "unfinished"); continue
            tr.text = JA[src]
        else:
            tr.text = src
    ET.indent(tree)
    tree.write(path, encoding="utf-8", xml_declaration=True)
    s = open(path).read().replace("<?xml version='1.0' encoding='utf-8'?>", '<?xml version="1.0" encoding="utf-8"?>\n<!DOCTYPE TS>')
    open(path, "w").write(s)
fill(ts[0], "en"); fill(ts[1], "ja")
