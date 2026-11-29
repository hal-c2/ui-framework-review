cmake_minimum_required(VERSION 3.21)
project(inbox-wasm LANGUAGES CXX)

# The Qt Quick entry (../qt), its QML and C++ unchanged but for the Q_OS_WASM branches, built
# with Qt for WebAssembly. What only a page needs lives here: src/wasm.cpp.
add_subdirectory(../qt qt)
target_sources(inbox PRIVATE src/wasm.cpp src/wasm.h)
target_include_directories(inbox PRIVATE src)
# The large store's mbox files are 110 MB; the heap starts big enough to hold them, then grows.
set_target_properties(inbox PROPERTIES QT_WASM_INITIAL_MEMORY "320MB" QT_WASM_MAXIMUM_MEMORY "2GB")
# The qt entry's search check for this kit (check.sh runs it in a page over both case sets).
set_target_properties(searchcheck PROPERTIES QT_WASM_INITIAL_MEMORY "320MB" QT_WASM_MAXIMUM_MEMORY "2GB")
