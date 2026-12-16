// SPDX-License-Identifier: GPL-3.0-or-later
#include <KPluginFactory>
#include <KQuickConfigModule>

// Settings apply immediately on the earbuds, so there is nothing to Apply or Reset.
class KcmGalaxyBuds : public KQuickConfigModule
{
    Q_OBJECT
public:
    KcmGalaxyBuds(QObject *parent, const KPluginMetaData &data)
        : KQuickConfigModule(parent, data)
    {
        setButtons(NoAdditionalButton);
    }
};

K_PLUGIN_CLASS_WITH_JSON(KcmGalaxyBuds, "kcm_galaxybuds.json")

#include "kcm_galaxybuds.moc"
