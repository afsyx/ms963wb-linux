cmake_minimum_required(VERSION 3.22)
project(havit-ms963wb VERSION 1.0.1 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 REQUIRED COMPONENTS Core Widgets Test)
find_package(PkgConfig REQUIRED)
pkg_check_modules(HIDAPI REQUIRED IMPORTED_TARGET hidapi-hidraw)

set(MS963WB_WARNINGS -Wall -Wextra -Wpedantic)

# Core library (UI-independent: Qt6::Core + hidapi-hidraw only)
add_library(ms963wb STATIC
    src/core/I18n.cpp
    src/core/KeyCodes.cpp
    src/core/HoldMap.cpp
    src/core/HidTransport.cpp
    src/core/HidApiTransport.cpp
    src/core/UsbfsTransport.cpp
    src/core/MockTransport.cpp
    src/core/Protocol.cpp
    src/core/DeviceModel.cpp
    src/core/ConfigStorage.cpp
)
target_include_directories(ms963wb PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/src)
target_link_libraries(ms963wb PUBLIC Qt6::Core PkgConfig::HIDAPI)
target_compile_options(ms963wb PRIVATE ${MS963WB_WARNINGS})

# UI library (Qt6::Widgets + ms963wb)
add_library(ms963wb_ui STATIC
    src/ui/ComboDialog.cpp
    src/ui/ButtonsTab.cpp
    src/ui/MacroTab.cpp
    src/ui/PerformanceTab.cpp
    src/ui/LedTab.cpp
    src/ui/HoldService.cpp
    src/ui/HelpButton.cpp
    src/ui/ServicesTab.cpp
    src/ui/SelfInstall.cpp
    src/ui/MainWindow.cpp
)
target_include_directories(ms963wb_ui PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/src)
target_link_libraries(ms963wb_ui PUBLIC ms963wb Qt6::Widgets)
target_compile_definitions(ms963wb_ui PUBLIC MS963WB_VERSION="${PROJECT_VERSION}")
target_compile_options(ms963wb_ui PRIVATE ${MS963WB_WARNINGS})

# GUI application
add_executable(havit-ms963wb
    src/ui/main.cpp
)
target_link_libraries(havit-ms963wb PRIVATE ms963wb_ui)
target_compile_options(havit-ms963wb PRIVATE ${MS963WB_WARNINGS})

# CLI tool
add_executable(ms963wb-cli
    src/cli/main.cpp
)
target_link_libraries(ms963wb-cli PRIVATE ms963wb)
target_compile_options(ms963wb-cli PRIVATE ${MS963WB_WARNINGS})

# Yan düğmeler için gerçek "basılı tutma" yardımcısı (evdev -> uinput, Qt gerektirmez)
add_executable(havit-hold
    src/hold/main.cpp
)
target_compile_options(havit-hold PRIVATE ${MS963WB_WARNINGS})

# Install targets
include(GNUInstallDirs)
install(TARGETS havit-ms963wb ms963wb-cli havit-hold RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(FILES packaging/havit-hold.service DESTINATION ${CMAKE_INSTALL_LIBDIR}/systemd/user)
install(FILES packaging/havit-ms963wb.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES packaging/havit-ms963wb.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps)

# Unit tests
enable_testing()
add_executable(test_ms963wb
    tests/test_ms963wb.cpp
)
target_link_libraries(test_ms963wb PRIVATE ms963wb Qt6::Test)
target_compile_options(test_ms963wb PRIVATE ${MS963WB_WARNINGS})
add_test(NAME test_ms963wb COMMAND test_ms963wb)

add_executable(test_ui
    tests/test_ui.cpp
)
target_link_libraries(test_ui PRIVATE ms963wb_ui Qt6::Test)
target_compile_options(test_ui PRIVATE ${MS963WB_WARNINGS})
add_test(NAME test_ui COMMAND test_ui)
set_tests_properties(test_ui PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen")
