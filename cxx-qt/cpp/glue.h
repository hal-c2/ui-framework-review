#pragma once
// What CXX-Qt 0.10 does not bind: the Quick style, the image provider, the
// translator, loadFromModule and QLocale's date and size formats.
#include "rust/cxx.h"

#include <QtCore/QString>
#include <QtQml/QQmlApplicationEngine>
#include <cstdint>

// Called once before QML loads: the Basic style, image://mail, exit(1) when Main fails.
void inbox_glue_init(QQmlApplicationEngine &engine);
// Loads Main; once its window has swapped its first frame, the store's rows may come in.
void inbox_load_main(QQmlApplicationEngine &engine);
// The default locale and the catalogue (.qm bytes) for "en" or "ja"; retranslates.
void inbox_set_language(rust::Str language, rust::Slice<const std::uint8_t> qm);
// SPEC §2: "14:05", "Nov 26" / "11月26日", "2025-03-01".
QString inbox_date_text(std::int64_t secs, std::int64_t now, bool japanese);
// The reading pane's date: the locale's date and time, UTC.
QString inbox_header_date(std::int64_t secs, bool japanese);
// "1.2 MB" in the locale's SI data size format.
QString inbox_format_size(std::int64_t bytes, bool japanese);
// Hands an URL to the desktop (http, https, mailto and saved files only; Rust checks).
void inbox_open_url(const QString &url);
void inbox_open_file(const QString &path);
