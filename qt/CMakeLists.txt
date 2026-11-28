cmake_minimum_required(VERSION 3.21)
project(inbox LANGUAGES CXX)

find_package(Qt6 6.8 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2 LinguistTools)
qt_standard_project_setup(REQUIRES 6.8)
set(CMAKE_CXX_STANDARD 20)

set_source_files_properties(qml/Theme.qml qml/Fmt.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_executable(inbox src/main.cpp src/issuemodel.cpp src/issuemodel.h
                  src/controller.cpp src/controller.h src/avatarprovider.h)

qt_add_qml_module(inbox
    URI Inbox
    VERSION 1.0
    QML_FILES
        qml/Main.qml qml/Theme.qml qml/Fmt.qml qml/Chip.qml qml/TopBar.qml
        qml/SideBar.qml qml/ListPane.qml qml/IssueRow.qml qml/DetailPane.qml
        qml/Conversation.qml qml/EditForm.qml qml/Insights.qml
        qml/SettingsDialog.qml qml/Panel.qml qml/Field.qml
)

qt_add_translations(inbox TS_FILES translations/inbox_en.ts translations/inbox_ja.ts)

target_link_libraries(inbox PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2)
target_include_directories(inbox PRIVATE src)
