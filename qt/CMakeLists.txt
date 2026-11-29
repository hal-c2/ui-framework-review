cmake_minimum_required(VERSION 3.21)
project(inbox LANGUAGES CXX)

find_package(Qt6 6.8 REQUIRED COMPONENTS Core Concurrent Gui Network Qml Quick QuickControls2 Svg LinguistTools)
find_package(KF6Mime 6.31 REQUIRED)
qt_standard_project_setup(REQUIRES 6.8 I18N_TRANSLATED_LANGUAGES ja)
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# OFF: the release build, QML compiled ahead of time by qmlcachegen.
# ON: the QML is shipped as source and compiled when it loads (the qtquick-jit variant).
option(INBOX_NO_CACHEGEN "Ship the QML as source, compiled at load" OFF)

# The store and search, shared by the app and the search check.
add_library(mailcore STATIC src/text.cpp src/text.h src/store.cpp src/store.h)
target_include_directories(mailcore PUBLIC src)
target_link_libraries(mailcore PUBLIC Qt6::Core Qt6::Concurrent KF6::Mime)

qt_add_executable(inbox src/main.cpp)
set_source_files_properties(qml/Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
if(INBOX_NO_CACHEGEN)
    set(cachegen NO_CACHEGEN)
endif()
qt_add_qml_module(inbox
    URI Inbox
    VERSION 1.0
    ${cachegen}
    QML_FILES
        qml/Main.qml qml/Theme.qml qml/Icon.qml qml/IconButton.qml qml/TopBar.qml qml/SideBar.qml
        qml/ConversationList.qml qml/ConversationRow.qml qml/Marked.qml qml/MessageView.qml
        qml/MessageHeader.qml qml/EarlierMessage.qml qml/PlainText.qml qml/AttachmentStrip.qml
        qml/ImagePreview.qml qml/Composer.qml qml/SettingsDialog.qml
    SOURCES
        src/mail.cpp src/mail.h src/images.cpp src/images.h src/sanitize.cpp src/sanitize.h
)
# The SVGs of corpus/icons, drawn at run time by Qt Svg.
file(GLOB icons RELATIVE ${CMAKE_CURRENT_SOURCE_DIR}/../corpus/icons ${CMAKE_CURRENT_SOURCE_DIR}/../corpus/icons/*.svg)
list(TRANSFORM icons PREPEND ${CMAKE_CURRENT_SOURCE_DIR}/../corpus/icons/)
qt_add_resources(inbox icons PREFIX /icons BASE ${CMAKE_CURRENT_SOURCE_DIR}/../corpus/icons FILES ${icons})
qt_add_translations(inbox
    TS_FILES translations/inbox_en.ts translations/inbox_ja.ts
    RESOURCE_PREFIX /i18n
    LUPDATE_OPTIONS -no-obsolete
)
target_link_libraries(inbox PRIVATE mailcore Qt6::Gui Qt6::Network Qt6::Quick Qt6::QuickControls2 Qt6::Svg)

qt_add_executable(searchcheck tests/searchcheck.cpp)
target_link_libraries(searchcheck PRIVATE mailcore)
enable_testing()
add_test(NAME search-small COMMAND searchcheck ${CMAKE_SOURCE_DIR}/../corpus/search-cases.json small ${CMAKE_SOURCE_DIR}/../corpus/small)

qt_add_executable(sanitizecheck tests/sanitizecheck.cpp src/sanitize.cpp src/sanitize.h)
target_include_directories(sanitizecheck PRIVATE src)
target_link_libraries(sanitizecheck PRIVATE Qt6::Gui)
