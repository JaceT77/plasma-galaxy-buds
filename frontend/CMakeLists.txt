# QML module shared by the KCM and the tray card: import org.kde.galaxybuds
ecm_add_qml_module(galaxybudsplugin URI org.kde.galaxybuds GENERATE_PLUGIN_SOURCE)
target_sources(galaxybudsplugin PRIVATE qml/budsclient.cpp qml/budsclient.h)
target_include_directories(galaxybudsplugin PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/qml)
target_link_libraries(galaxybudsplugin PRIVATE Qt6::Core Qt6::DBus Qt6::Qml KF6::I18n)
ecm_finalize_qml_module(galaxybudsplugin DESTINATION ${KDE_INSTALL_QMLDIR})

add_subdirectory(kcm)
