// SPDX-License-Identifier: GPL-3.0-or-later
#include "budsclient.h"

#include <KLocalizedString>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QDBusServiceWatcher>
#include <QDBusArgument>
#include <QDBusVariant>

using namespace Qt::StringLiterals;

static const QString Service = u"org.kde.GalaxyBuds"_s;
static const QString Path = u"/org/kde/GalaxyBuds"_s;
static const QString Interface = u"org.kde.GalaxyBuds1"_s;
static const QString PropertiesInterface = u"org.freedesktop.DBus.Properties"_s;

BudsClient::BudsClient(QObject *parent)
    : QObject(parent)
{
    auto bus = QDBusConnection::sessionBus();
    m_watcher = new QDBusServiceWatcher(Service, bus, QDBusServiceWatcher::WatchForOwnerChange, this);
    connect(m_watcher, &QDBusServiceWatcher::serviceRegistered, this, [this] {
        setAvailable(true);
        fetchAll();
    });
    connect(m_watcher, &QDBusServiceWatcher::serviceUnregistered, this, [this] {
        m_props.clear();
        m_settings.clear();
        setAvailable(false);
        Q_EMIT changed();
    });
    bus.connect(Service, Path, PropertiesInterface, u"PropertiesChanged"_s, this,
                SLOT(onPropertiesChanged(QString, QVariantMap, QStringList)));

    if (bus.interface()->isServiceRegistered(Service)) {
        setAvailable(true);
        fetchAll();
    } else {
        startService();
    }
}

void BudsClient::setAvailable(bool available)
{
    if (m_available != available) {
        m_available = available;
        Q_EMIT availableChanged();
    }
}

void BudsClient::startService()
{
    QDBusConnection::sessionBus().interface()->asyncCall(u"StartServiceByName"_s, Service, 0u);
}

void BudsClient::fetchAll()
{
    auto msg = QDBusMessage::createMethodCall(Service, Path, PropertiesInterface, u"GetAll"_s);
    msg << Interface;
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *w) {
        w->deleteLater();
        QDBusPendingReply<QVariantMap> reply = *w;
        if (reply.isError()) {
            return;
        }
        m_props = reply.value();
        updateSettings();
        Q_EMIT changed();
    });
}

void BudsClient::onPropertiesChanged(const QString &interface, const QVariantMap &changedProps, const QStringList &invalidated)
{
    if (interface != Interface) {
        return;
    }
    for (auto it = changedProps.cbegin(); it != changedProps.cend(); ++it) {
        m_props.insert(it.key(), it.value());
    }
    if (changedProps.contains(u"Settings"_s)) {
        updateSettings();
    }
    if (!invalidated.isEmpty()) {
        fetchAll();
    }
    Q_EMIT changed();
}

void BudsClient::call(const QString &method, const QVariantList &args)
{
    auto msg = QDBusMessage::createMethodCall(Service, Path, Interface, method);
    msg.setArguments(args);
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *w) {
        w->deleteLater();
        QDBusPendingReply<> reply = *w;
        if (reply.isError()) {
            Q_EMIT errorOccurred(reply.error().message());
        }
    });
}

void BudsClient::setNoiseControlMode(const QString &mode)
{
    call(u"SetNoiseControlMode"_s, {mode});
}

void BudsClient::setEqualizerPreset(int preset)
{
    call(u"SetEqualizerPreset"_s, {preset});
}

void BudsClient::setAmbientVolume(int volume)
{
    call(u"SetAmbientVolume"_s, {volume});
}

void BudsClient::findMyBuds(bool start)
{
    call(u"FindMyBuds"_s, {start});
}

void BudsClient::updateSettings()
{
    const QVariant v = m_props.value(u"Settings"_s);
    m_settings = v.canConvert<QDBusArgument>() ? qdbus_cast<QVariantMap>(v.value<QDBusArgument>()) : v.toMap();
}

void BudsClient::setSetting(const QString &key, const QVariant &value)
{
    // Send bools as `b` and everything else as `i`
    const QVariant typed = value.typeId() == QMetaType::Bool ? value : QVariant(value.toInt());
    call(u"SetSetting"_s, {key, QVariant::fromValue(QDBusVariant(typed))});
}

QStringList BudsClient::equalizerPresets() const
{
    return {i18nc("equalizer preset", "Off"),
            i18nc("equalizer preset", "Bass boost"),
            i18nc("equalizer preset", "Soft"),
            i18nc("equalizer preset", "Dynamic"),
            i18nc("equalizer preset", "Clear"),
            i18nc("equalizer preset", "Treble boost")};
}

QString BudsClient::noiseModeLabel(const QString &mode) const
{
    if (mode == "anc"_L1) return i18nc("noise control mode", "Noise cancelling");
    if (mode == "ambient"_L1) return i18nc("noise control mode", "Ambient sound");
    if (mode == "adaptive"_L1) return i18nc("noise control mode", "Adaptive");
    return i18nc("noise control mode", "Off");
}

QString BudsClient::noiseModeIcon(const QString &mode) const
{
    if (mode == "anc"_L1) return u"audio-headphones-symbolic"_s;
    if (mode == "ambient"_L1) return u"audio-input-microphone-symbolic"_s;
    if (mode == "adaptive"_L1) return u"adjustlevels"_s;
    return u"audio-volume-muted-symbolic"_s;
}

QString BudsClient::placementLabel(const QString &placement) const
{
    if (placement == "wearing"_L1) return i18nc("earbud placement", "In ear");
    if (placement == "idle"_L1) return i18nc("earbud placement", "Not worn");
    if (placement == "case"_L1) return i18nc("earbud placement", "In case");
    return i18nc("earbud placement", "Disconnected");
}

QString BudsClient::batteryIcon(int percent, bool charging) const
{
    if (percent < 0) return u"battery-missing"_s;
    const int step = qBound(0, (percent + 5) / 10 * 10, 100);
    return u"battery-%1%2"_s.arg(step, 3, 10, QLatin1Char('0')).arg(charging ? u"-charging"_s : QString());
}
