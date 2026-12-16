// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QObject>
#include <QQmlEngine>
#include <QStringList>
#include <QVariantMap>

class QDBusServiceWatcher;

/**
 * QML-facing mirror of the galaxybudsd service (org.kde.GalaxyBuds1 on the
 * session bus). Shared by the System Settings module and the tray card.
 */
class BudsClient : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

    Q_PROPERTY(bool available READ available NOTIFY availableChanged)
    Q_PROPERTY(bool connected READ connected NOTIFY changed)
    Q_PROPERTY(QString deviceName READ deviceName NOTIFY changed)
    Q_PROPERTY(QString address READ address NOTIFY changed)
    Q_PROPERTY(QString model READ model NOTIFY changed)
    Q_PROPERTY(int batteryLeft READ batteryLeft NOTIFY changed)
    Q_PROPERTY(int batteryRight READ batteryRight NOTIFY changed)
    Q_PROPERTY(int batteryCase READ batteryCase NOTIFY changed)
    Q_PROPERTY(bool chargingLeft READ chargingLeft NOTIFY changed)
    Q_PROPERTY(bool chargingRight READ chargingRight NOTIFY changed)
    Q_PROPERTY(bool chargingCase READ chargingCase NOTIFY changed)
    Q_PROPERTY(QString placementLeft READ placementLeft NOTIFY changed)
    Q_PROPERTY(QString placementRight READ placementRight NOTIFY changed)
    Q_PROPERTY(QString noiseControlMode READ noiseControlMode NOTIFY changed)
    Q_PROPERTY(QStringList noiseControlModes READ noiseControlModes NOTIFY changed)
    Q_PROPERTY(int equalizerPreset READ equalizerPreset NOTIFY changed)
    Q_PROPERTY(int ambientVolume READ ambientVolume NOTIFY changed)
    Q_PROPERTY(int ambientVolumeMax READ ambientVolumeMax NOTIFY changed)
    Q_PROPERTY(QStringList equalizerPresets READ equalizerPresets CONSTANT)
    /// Device settings the connected model supports, by key (see daemon/src/settings.rs).
    Q_PROPERTY(QVariantMap settings READ settings NOTIFY changed)

public:
    explicit BudsClient(QObject *parent = nullptr);

    bool available() const { return m_available; }
    bool connected() const { return prop<bool>(QStringLiteral("Connected"), false); }
    QString deviceName() const { return prop<QString>(QStringLiteral("DeviceName"), {}); }
    QString address() const { return prop<QString>(QStringLiteral("Address"), {}); }
    QString model() const { return prop<QString>(QStringLiteral("Model"), {}); }
    int batteryLeft() const { return prop<int>(QStringLiteral("BatteryLeft"), -1); }
    int batteryRight() const { return prop<int>(QStringLiteral("BatteryRight"), -1); }
    int batteryCase() const { return prop<int>(QStringLiteral("BatteryCase"), -1); }
    bool chargingLeft() const { return prop<bool>(QStringLiteral("ChargingLeft"), false); }
    bool chargingRight() const { return prop<bool>(QStringLiteral("ChargingRight"), false); }
    bool chargingCase() const { return prop<bool>(QStringLiteral("ChargingCase"), false); }
    QString placementLeft() const { return prop<QString>(QStringLiteral("PlacementLeft"), {}); }
    QString placementRight() const { return prop<QString>(QStringLiteral("PlacementRight"), {}); }
    QString noiseControlMode() const { return prop<QString>(QStringLiteral("NoiseControlMode"), {}); }
    QStringList noiseControlModes() const { return prop<QStringList>(QStringLiteral("NoiseControlModes"), {}); }
    int equalizerPreset() const { return prop<int>(QStringLiteral("EqualizerPreset"), 0); }
    int ambientVolume() const { return prop<int>(QStringLiteral("AmbientVolume"), 0); }
    int ambientVolumeMax() const { return prop<int>(QStringLiteral("AmbientVolumeMax"), 0); }
    QStringList equalizerPresets() const;
    QVariantMap settings() const { return m_settings; }

    /// Human readable name for "off", "anc", "ambient", "adaptive".
    Q_INVOKABLE QString noiseModeLabel(const QString &mode) const;
    /// Breeze icon for a noise control mode.
    Q_INVOKABLE QString noiseModeIcon(const QString &mode) const;
    /// Human readable earbud placement ("wearing", "idle", "case", ...).
    Q_INVOKABLE QString placementLabel(const QString &placement) const;
    /// Breeze battery icon name for a percentage.
    Q_INVOKABLE QString batteryIcon(int percent, bool charging) const;

    Q_INVOKABLE void setNoiseControlMode(const QString &mode);
    Q_INVOKABLE void setEqualizerPreset(int preset);
    Q_INVOKABLE void setAmbientVolume(int volume);
    Q_INVOKABLE void findMyBuds(bool start);
    /// Changes one entry of `settings`; bools and ints are accepted.
    Q_INVOKABLE void setSetting(const QString &key, const QVariant &value);
    /// Starts the daemon through D-Bus activation if it is not running.
    Q_INVOKABLE void startService();

Q_SIGNALS:
    void availableChanged();
    void changed();
    void errorOccurred(const QString &message);

private Q_SLOTS:
    void onPropertiesChanged(const QString &interface, const QVariantMap &changed, const QStringList &invalidated);

private:
    template<typename T>
    T prop(const QString &key, const T &fallback) const
    {
        const auto it = m_props.constFind(key);
        return it == m_props.constEnd() ? fallback : it->template value<T>();
    }
    void setAvailable(bool available);
    void fetchAll();
    void call(const QString &method, const QVariantList &args);

    QDBusServiceWatcher *m_watcher = nullptr;
    QVariantMap m_props;
    QVariantMap m_settings; // decoded copy of m_props["Settings"]
    void updateSettings();
    bool m_available = false;
};
