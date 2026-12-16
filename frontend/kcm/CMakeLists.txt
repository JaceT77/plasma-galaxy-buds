# System Settings > Hardware > Galaxy Buds (QML lives in ui/)
kcmutils_add_qml_kcm(kcm_galaxybuds SOURCES kcm_galaxybuds.cpp)
target_link_libraries(kcm_galaxybuds PRIVATE KF6::KCMUtilsQuick KF6::CoreAddons KF6::I18n)
