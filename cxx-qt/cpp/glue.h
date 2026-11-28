#pragma once
// What the inbox needs from Qt that CXX-Qt does not bind: the translator and
// the default locale, the engine's retranslate, the Controls style, and the
// avatar image provider. Rust reaches it through extern "C++" functions.
#include "rust/cxx.h"
#include <QtQml/QQmlApplicationEngine>

void inbox_glue_init(QQmlApplicationEngine &engine, rust::Str dataDir);
void inbox_load_main(QQmlApplicationEngine &engine);
void inbox_set_language(rust::Str lang, rust::Slice<const uint8_t> qm);
