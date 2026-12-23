# Spectra.Mail.Html (M15): HtmlView, a QML item that lays out and draws a
# mail's (already sanitised) HTML with litehtml on QPainter. No network:
# only data: pictures are drawn.
cmake_minimum_required(VERSION 3.21)
project(spectra-mail-html LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Gui Quick)
qt_policy(SET QTP0001 NEW)
find_package(litehtml REQUIRED)

set(QML_DIR "lib/qt-6/qml" CACHE STRING "Where the QML module is installed, below the prefix")

qt_add_qml_module(spectramailhtml
    URI Spectra.Mail.Html
    VERSION 1.0
    PLUGIN_TARGET spectramailhtml
    OUTPUT_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/Spectra/Mail/Html
    SOURCES
        src/container.cpp src/container.h
        src/fonts.cpp src/fonts.h
        src/images.cpp src/images.h
        src/htmlview.cpp src/htmlview.h
        src/selection.cpp src/selection.h
        src/activation.cpp src/activation.h
        src/report.cpp
)
target_include_directories(spectramailhtml PRIVATE src)
target_link_libraries(spectramailhtml PRIVATE Qt6::Gui Qt6::Quick litehtml)
target_compile_options(spectramailhtml PRIVATE -Wall -Wextra)

install(TARGETS spectramailhtml LIBRARY DESTINATION ${QML_DIR}/Spectra/Mail/Html)
install(FILES
    ${CMAKE_CURRENT_BINARY_DIR}/Spectra/Mail/Html/qmldir
    ${CMAKE_CURRENT_BINARY_DIR}/Spectra/Mail/Html/spectramailhtml.qmltypes
    DESTINATION ${QML_DIR}/Spectra/Mail/Html)
