#pragma once
#include <QByteArray>
#include <QString>

class QQmlApplicationEngine;

// What a page does differently from a desktop (SPEC §1, §5): the store is files the page puts in
// Emscripten's in-memory file system once the window is up, fonts come with the build, files go
// out through the browser.
namespace wasm {

// Before the store opens: MAIL_STORE and MAIL_DRAFTS_DIR, the fonts, the remote image proxy.
void setUp();
// Tells the page once the window has drawn its first frame, so the store is fetched after it.
void signalFirstFrame(QQmlApplicationEngine &engine);
// Asks the page to fetch the store again (Retry after Mail::storeFailed).
void fetchStore();
// "Save": the browser's download of `bytes` as `name`.
void download(const QString &name, const QString &mime, const QByteArray &bytes);
// "Open": the browser shows the bytes in a new tab.
void open(const QString &mime, const QByteArray &bytes);

} // namespace wasm
