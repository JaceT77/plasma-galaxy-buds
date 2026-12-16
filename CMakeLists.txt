# SPDX-License-Identifier: GPL-3.0-or-later
cmake_minimum_required(VERSION 3.22)
project(galaxy-buds-kde VERSION 0.1.0)

set(QT_MIN_VERSION 6.6)
set(KF_MIN_VERSION 6.0)

find_package(ECM ${KF_MIN_VERSION} REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})

include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings NO_POLICY_SCOPE)
include(ECMQmlModule)
include(FeatureSummary)

find_package(Qt6 ${QT_MIN_VERSION} REQUIRED COMPONENTS Core DBus Qml Quick)
find_package(KF6 ${KF_MIN_VERSION} REQUIRED COMPONENTS KCMUtils I18n CoreAddons)

add_definitions(-DTRANSLATION_DOMAIN="galaxybuds")

# ---- Rust daemon -------------------------------------------------------------
option(BUILD_DAEMON "Build galaxybudsd with cargo" ON)
if(BUILD_DAEMON)
    find_program(CARGO cargo REQUIRED)
    set(DAEMON_BIN ${CMAKE_SOURCE_DIR}/daemon/target/release/galaxybudsd)
    add_custom_target(galaxybudsd ALL
        COMMAND ${CARGO} build --release --locked
        WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}/daemon
        BYPRODUCTS ${DAEMON_BIN}
        COMMENT "Building galaxybudsd (cargo)"
        USES_TERMINAL)
    install(PROGRAMS ${DAEMON_BIN} DESTINATION ${KDE_INSTALL_BINDIR})
endif()

# D-Bus activation and the systemd user unit
configure_file(data/org.kde.GalaxyBuds.service.in ${CMAKE_BINARY_DIR}/org.kde.GalaxyBuds.service @ONLY)
configure_file(data/galaxybudsd.service.in ${CMAKE_BINARY_DIR}/galaxybudsd.service @ONLY)
install(FILES ${CMAKE_BINARY_DIR}/org.kde.GalaxyBuds.service DESTINATION ${KDE_INSTALL_DBUSSERVICEDIR})
install(FILES ${CMAKE_BINARY_DIR}/galaxybudsd.service DESTINATION ${KDE_INSTALL_SYSTEMDUSERUNITDIR})
install(FILES data/org.kde.GalaxyBuds1.xml DESTINATION ${KDE_INSTALL_DBUSINTERFACEDIR})

add_subdirectory(frontend)

feature_summary(WHAT ALL FATAL_ON_MISSING_REQUIRED_PACKAGES)
