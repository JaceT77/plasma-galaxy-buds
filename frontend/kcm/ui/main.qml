// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCM
import org.kde.galaxybuds

KCM.SimpleKCM {
    id: root
    readonly property var buds: BudsClient
    readonly property var s: BudsClient.settings
    function has(key) { return s[key] !== undefined; }
    function hasAny(keys) { return keys.some(k => has(k)); }

    property string lastError: ""
    Connections {
        target: BudsClient
        function onErrorOccurred(message) { root.lastError = message; }
    }

    header: Kirigami.InlineMessage {
        visible: root.lastError.length > 0
        type: Kirigami.MessageType.Error
        text: root.lastError
        showCloseButton: true
        position: Kirigami.InlineMessage.Position.Header
        onVisibleChanged: if (!visible) root.lastError = ""
    }

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4
        visible: !root.buds.connected
        icon.name: "audio-headphones"
        text: !root.buds.available ? i18n("The Galaxy Buds service is not running")
            : root.buds.deviceName ? i18n("%1 is not connected", root.buds.deviceName)
            : i18n("No paired Galaxy Buds found")
        explanation: !root.buds.available ? i18n("Start it here, or check that galaxybudsd is installed.")
            : i18n("Take the earbuds out of the case, or connect them in Bluetooth settings.")
        helpfulAction: Kirigami.Action {
            icon.name: root.buds.available ? "preferences-system-bluetooth" : "media-playback-start"
            text: root.buds.available ? i18n("Bluetooth Settings…") : i18n("Start Service")
            onTriggered: root.buds.available ? KCM.KCMLauncher.openSystemSettings("kcm_bluetooth") : root.buds.startService()
        }
    }

    ColumnLayout {
        visible: root.buds.connected
        width: parent.width
        spacing: Kirigami.Units.largeSpacing

        // ---- device and batteries ------------------------------------------
        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: Kirigami.Units.largeSpacing
            Kirigami.Icon {
                source: "audio-headphones"
                Layout.preferredWidth: Kirigami.Units.iconSizes.huge
                Layout.preferredHeight: Kirigami.Units.iconSizes.huge
            }
            ColumnLayout {
                spacing: 0
                Kirigami.Heading { text: root.buds.deviceName; level: 2; textFormat: Text.PlainText }
                QQC2.Label { text: root.buds.model; opacity: 0.7 }
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: Kirigami.Units.gridUnit * 2
            BatteryTile {
                label: i18n("Left"); percent: root.buds.batteryLeft; charging: root.buds.chargingLeft
                detail: root.buds.placementLabel(root.buds.placementLeft)
            }
            BatteryTile {
                label: i18n("Right"); percent: root.buds.batteryRight; charging: root.buds.chargingRight
                detail: root.buds.placementLabel(root.buds.placementRight)
            }
            BatteryTile {
                // The case reports 0 while it is closed and out of reach
                visible: root.buds.batteryCase > 0
                label: i18n("Case"); percent: root.buds.batteryCase; charging: root.buds.chargingCase
                detail: root.buds.chargingCase ? i18n("Charging") : ""
            }
        }

        Kirigami.Separator { Layout.fillWidth: true }

        Kirigami.FormLayout {
            Layout.fillWidth: true

            // ---- noise control ----------------------------------------------
            Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Noise Control") }

            ColumnLayout {
                Kirigami.FormData.label: i18n("Mode:")
                spacing: 0
                QQC2.ButtonGroup { id: noiseGroup }
                Repeater {
                    model: root.buds.noiseControlModes
                    QQC2.RadioButton {
                        required property string modelData
                        QQC2.ButtonGroup.group: noiseGroup
                        text: root.buds.noiseModeLabel(modelData)
                        checked: root.buds.noiseControlMode === modelData
                        onClicked: root.buds.setNoiseControlMode(modelData)
                    }
                }
            }
            SettingSwitch { key: "ancLevelHigh"; text: i18n("Stronger noise cancelling") }
            SettingSlider {
                key: "ancLevel"; to: 4
                Kirigami.FormData.label: i18n("Noise cancelling level:")
                enabled: root.buds.noiseControlMode === "anc"
                leftLabel: i18nc("noise cancelling strength", "Low"); rightLabel: i18nc("noise cancelling strength", "High")
            }
            SettingSwitch { key: "noiseControlsWithOneEarbud"; text: i18n("Allow noise control with one earbud in") }
            SettingSwitch {
                key: "detectConversations"; text: i18n("Detect conversations")
                Kirigami.FormData.label: i18n("Conversations:")
            }
            SettingCombo {
                key: "detectConversationsDuration"
                enabled: root.s.detectConversations === true
                Kirigami.FormData.label: i18n("Return to previous mode after:")
                model: [i18n("5 seconds"), i18n("10 seconds"), i18n("15 seconds")]
            }
            SettingSwitch { key: "sirenDetect"; text: i18n("Switch to ambient sound when a siren is detected") }

            // ---- ambient sound ----------------------------------------------
            Kirigami.Separator {
                Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Ambient Sound")
                visible: root.buds.noiseControlModes.includes("ambient")
            }
            RowLayout {
                Kirigami.FormData.label: i18n("Level:")
                visible: root.buds.ambientVolumeMax > 0 && root.buds.noiseControlModes.includes("ambient") && root.s.ambientCustom !== true
                QQC2.Slider {
                    id: ambient
                    from: 0; to: root.buds.ambientVolumeMax; stepSize: 1; snapMode: QQC2.Slider.SnapAlways
                    value: root.buds.ambientVolume
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                    onMoved: root.buds.setAmbientVolume(value)
                    onPressedChanged: if (!pressed) value = Qt.binding(() => root.buds.ambientVolume)
                }
                QQC2.Label { text: i18nc("level, of max", "%1 of %2", Math.round(ambient.value), ambient.to) }
            }
            SettingSwitch { key: "extraHighAmbient"; text: i18n("Extra loud ambient sound") }
            SettingSwitch { key: "ambientCustom"; text: i18n("Customize ambient sound per ear") }
            SettingSlider {
                key: "ambientCustomLeft"; visible: root.has(key) && root.s.ambientCustom === true
                Kirigami.FormData.label: i18n("Left ear:"); to: root.s.extraHighAmbient === true ? 4 : 2
            }
            SettingSlider {
                key: "ambientCustomRight"; visible: root.has(key) && root.s.ambientCustom === true
                Kirigami.FormData.label: i18n("Right ear:"); to: root.s.extraHighAmbient === true ? 4 : 2
            }
            SettingSlider {
                key: "ambientCustomTone"; visible: root.has(key) && root.s.ambientCustom === true
                Kirigami.FormData.label: i18n("Tone:"); to: 4
                leftLabel: i18nc("ambient tone", "Soft"); rightLabel: i18nc("ambient tone", "Clear")
            }
            SettingSwitch { key: "sidetone"; text: i18n("Hear your own voice during calls") }

            // ---- sound ------------------------------------------------------
            Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Sound") }
            QQC2.ComboBox {
                id: eq
                Kirigami.FormData.label: i18n("Equalizer:")
                model: root.buds.equalizerPresets
                currentIndex: root.buds.equalizerPreset
                onActivated: index => {
                    root.buds.setEqualizerPreset(index);
                    currentIndex = Qt.binding(() => root.buds.equalizerPreset);
                }
            }
            SettingSwitch { key: "adaptiveEq"; text: i18n("Adapt sound to the fit of your earbuds") }
            SettingSwitch { key: "adaptiveVolume"; text: i18n("Adjust volume to your surroundings") }
            SettingSlider {
                key: "stereoBalance"; to: 32
                Kirigami.FormData.label: i18n("Balance:")
                leftLabel: i18nc("stereo balance", "Left"); rightLabel: i18nc("stereo balance", "Right")
                showValue: false
            }
            SettingSwitch { key: "gameMode"; text: i18n("Game mode (lower audio latency)") }

            // ---- touch controls ---------------------------------------------
            Kirigami.Separator {
                Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Touch Controls")
                visible: root.hasAny(["touchControls", "touchSingleTap", "touchHoldLeft"])
            }
            SettingSwitch { key: "touchControls"; text: i18n("Enable touch controls") }
            ColumnLayout {
                Kirigami.FormData.label: i18n("Gestures:")
                visible: root.hasAny(["touchSingleTap", "touchSwipe"])
                enabled: root.s.touchControls !== false
                spacing: 0
                SettingCheck { key: "touchSingleTap"; text: i18n("Single tap: play or pause") }
                SettingCheck { key: "touchDoubleTap"; text: i18n("Double tap: next track, answer call") }
                SettingCheck { key: "touchTripleTap"; text: i18n("Triple tap: previous track") }
                SettingCheck { key: "touchHold"; text: i18n("Touch and hold") }
                SettingCheck { key: "touchSwipe"; text: i18n("Swipe: volume") }
                SettingCheck { key: "touchDoubleTapCall"; text: i18n("Double tap during calls") }
                SettingCheck { key: "touchHoldCall"; text: i18n("Touch and hold during calls") }
            }
            SettingCombo {
                key: "touchHoldLeft"; Kirigami.FormData.label: i18n("Touch and hold, left:")
                model: root.holdActions; offset: 1
                enabled: root.s.touchControls !== false && root.s.touchHold !== false
            }
            NoiseCycle { key: "noiseCycleLeft"; visible: root.has(key) && root.s.touchHoldLeft === 2 }
            SettingCombo {
                key: "touchHoldRight"; Kirigami.FormData.label: i18n("Touch and hold, right:")
                model: root.holdActions; offset: 1
                enabled: root.s.touchControls !== false && root.s.touchHold !== false
            }
            NoiseCycle { key: "noiseCycleRight"; visible: root.has(key) && root.s.touchHoldRight === 2 }
            SettingSwitch { key: "doubleTapVolume"; text: i18n("Double-tap the edge to change volume") }

            // ---- calls and connection ---------------------------------------
            Kirigami.Separator {
                Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Calls and Connection")
                visible: root.hasAny(["callPathControl", "extraClearCall", "seamlessConnection", "autoPause", "voiceWakeUp"])
            }
            SettingSwitch { key: "callPathControl"; text: i18n("Move calls to the earbuds when you put them in") }
            SettingSwitch { key: "extraClearCall"; text: i18n("Extra clear call sound") }
            SettingSwitch { key: "seamlessConnection"; text: i18n("Seamless earbud connection between Samsung devices") }
            SettingSwitch { key: "autoPause"; text: i18n("Pause media when an earbud is taken out") }
            SettingSwitch { key: "voiceWakeUp"; text: i18n("Voice wake-up for the voice assistant") }

            // ---- find -------------------------------------------------------
            Kirigami.Separator { Kirigami.FormData.isSection: true; Kirigami.FormData.label: i18n("Find My Earbuds") }
            RowLayout {
                id: findRow
                property bool ringing: false
                QQC2.Button {
                    icon.name: findRow.ringing ? "media-playback-stop" : "irc-voice"
                    text: findRow.ringing ? i18n("Stop") : i18n("Ring")
                    onClicked: { findRow.ringing = !findRow.ringing; root.buds.findMyBuds(findRow.ringing); }
                }
                QQC2.Label {
                    text: i18n("Take them out of your ears first: the sound is loud.")
                    opacity: 0.7
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
            }
        }
    }

    readonly property var holdActions: [i18n("Voice assistant"), i18n("Switch noise control"), i18n("Volume down / up"), i18n("Spotify")]

    // ---- reusable rows ------------------------------------------------------
    // Each row hides itself when the connected model does not report its key,
    // and snaps back to the device value after the user changes it.
    component SettingSwitch: QQC2.Switch {
        required property string key
        visible: root.has(key)
        checked: root.s[key] === true
        onToggled: {
            root.buds.setSetting(key, checked);
            checked = Qt.binding(() => root.s[key] === true);
        }
    }
    component SettingCheck: QQC2.CheckBox {
        required property string key
        visible: root.has(key)
        checked: root.s[key] === true
        onToggled: {
            root.buds.setSetting(key, checked);
            checked = Qt.binding(() => root.s[key] === true);
        }
    }
    component SettingCombo: QQC2.ComboBox {
        required property string key
        property int offset: 0
        visible: root.has(key)
        currentIndex: (root.s[key] ?? offset) - offset
        onActivated: index => {
            root.buds.setSetting(key, index + offset);
            currentIndex = Qt.binding(() => (root.s[key] ?? offset) - offset);
        }
    }
    component SettingSlider: RowLayout {
        id: row
        required property string key
        property alias to: slider.to
        property string leftLabel
        property string rightLabel
        property bool showValue: true
        visible: root.has(key)
        QQC2.Label { visible: row.leftLabel.length > 0; text: row.leftLabel; opacity: 0.7 }
        QQC2.Slider {
            id: slider
            from: 0; stepSize: 1; snapMode: QQC2.Slider.SnapAlways
            value: root.s[row.key] ?? 0
            Layout.preferredWidth: Kirigami.Units.gridUnit * 12
            // Apply each step while dragging, so the change can be heard right away
            onMoved: {
                const v = Math.round(value);
                if (v !== root.s[row.key]) root.buds.setSetting(row.key, v);
            }
            onPressedChanged: if (!pressed) value = Qt.binding(() => root.s[row.key] ?? 0)
        }
        QQC2.Label { visible: row.rightLabel.length > 0; text: row.rightLabel; opacity: 0.7 }
        QQC2.Label {
            visible: row.showValue
            // Shown 1-based ("3 / 5") so the lowest step does not read as "off"
            text: i18nc("slider step, of total", "%1 / %2", Math.round(slider.value) + 1, Math.round(slider.to) + 1)
        }
    }
    // Which modes touch-and-hold switches between (bits: ambient 1, adaptive 2, off 4, ANC 8)
    component NoiseCycle: RowLayout {
        id: cycle
        required property string key
        readonly property int mask: root.s[key] ?? 0
        Kirigami.FormData.label: i18n("Switches between:")
        Repeater {
            model: [
                { bit: 8, mode: "anc" }, { bit: 1, mode: "ambient" },
                { bit: 2, mode: "adaptive" }, { bit: 4, mode: "off" }
            ].filter(m => root.buds.noiseControlModes.includes(m.mode))
            QQC2.CheckBox {
                required property var modelData
                text: root.buds.noiseModeLabel(modelData.mode)
                checked: (cycle.mask & modelData.bit) !== 0
                onToggled: {
                    root.buds.setSetting(cycle.key, cycle.mask ^ modelData.bit);
                    checked = Qt.binding(() => (cycle.mask & modelData.bit) !== 0);
                }
            }
        }
    }
    component BatteryTile: ColumnLayout {
        property string label
        property int percent: -1
        property bool charging: false
        property string detail
        spacing: Kirigami.Units.smallSpacing
        Kirigami.Icon {
            Layout.alignment: Qt.AlignHCenter
            source: root.buds.batteryIcon(percent, charging)
            Layout.preferredWidth: Kirigami.Units.iconSizes.medium
            Layout.preferredHeight: Kirigami.Units.iconSizes.medium
        }
        QQC2.Label {
            Layout.alignment: Qt.AlignHCenter
            text: percent >= 0 ? i18nc("battery level", "%1%", percent) : "–"
            font.weight: Font.DemiBold
        }
        QQC2.Label { Layout.alignment: Qt.AlignHCenter; text: label }
        QQC2.Label { Layout.alignment: Qt.AlignHCenter; text: detail; opacity: 0.7; font: Kirigami.Theme.smallFont }
    }
}
