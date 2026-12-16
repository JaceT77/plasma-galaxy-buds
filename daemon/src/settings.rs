//! Every device setting beyond the basics: which models have it, where it sits
//! in EXTENDED_STATUS_UPDATED, and which message changes it.
//! Layouts and message ids follow GalaxyBudsClient (ExtendedStatusUpdateDecoder,
//! the *Encoder classes and the per-model DeviceSpec feature tables).

use crate::model::Model;
use crate::protocol::Message;
use std::collections::BTreeMap;

mod msg {
    pub const EXTRA_CLEAR_SOUND_CALL: u8 = 72;
    pub const PAUSE_MEDIA_WHEN_ONE_BUD_REMOVED: u8 = 108;
    pub const SET_CALL_PATH_CONTROL: u8 = 110;
    pub const SET_ANC_WITH_ONE_EARBUD: u8 = 111;
    pub const SET_TOUCH_AND_HOLD_NOISE_CONTROLS: u8 = 121;
    pub const SET_DETECT_CONVERSATIONS: u8 = 122;
    pub const SET_DETECT_CONVERSATIONS_DURATION: u8 = 123;
    pub const CUSTOMIZE_AMBIENT_SOUND: u8 = 130;
    pub const NOISE_REDUCTION_LEVEL: u8 = 131;
    pub const ADJUST_SOUND_SYNC: u8 = 133;
    pub const SET_SIDETONE: u8 = 139;
    pub const SET_HEARING_ENHANCEMENTS: u8 = 143;
    pub const LOCK_TOUCHPAD: u8 = 144;
    pub const SET_TOUCHPAD_OPTION: u8 = 146;
    pub const OUTSIDE_DOUBLE_TAP: u8 = 149;
    pub const EXTRA_HIGH_AMBIENT: u8 = 150;
    pub const SET_VOICE_WAKE_UP: u8 = 151;
    pub const SET_SEAMLESS_CONNECTION: u8 = 175;
    pub const ADAPTIVE_EQ_VOLUME_CONTROL: u8 = 217;
    pub const ADAPTIVE_EQ_CONTROL: u8 = 218;
    pub const UASC_SIREN_DETECT: u8 = 222;
}

/// Feature flags per model; "Name@N" needs extended-status revision N or later.
fn features(model: Model) -> &'static [&'static str] {
    use Model::*;
    match model {
        BudsPlus => &["TouchpadLock", "AmbientSidetone@8", "AmbientExtraLoud@9", "SeamlessConnection@11", "GamingMode", "DoubleTapVolume", "CallPathControl@13", "AdjustSoundSync"],
        BudsLive => &["TouchpadLock", "SeamlessConnection@3", "GamingMode", "StereoPan@7", "BixbyWakeup@1", "CallPathControl@8", "AdjustSoundSync"],
        BudsPro => &["SeamlessConnection", "StereoPan@5", "DoubleTapVolume@7", "DetectConversations", "TouchpadLock", "GamingMode", "BixbyWakeup", "AncNoiseReductionLevels", "AmbientSidetone@8", "AmbientCustomize@8", "AmbientCustomizeLegacy@8", "CallPathControl@10", "NoiseControlModeDualSide@8", "NoiseControlsWithOneEarbud@8"],
        Buds2 => &["SeamlessConnection", "StereoPan", "TouchpadLock", "GamingMode", "BixbyWakeup", "DoubleTapVolume@5", "AdvancedTouchLock@4", "AdvancedTouchLockForCalls@7", "NoiseControlsWithOneEarbud@3", "AmbientCustomize@5", "AmbientSidetone@6", "CallPathControl@7", "NoiseControlModeDualSide@5", "AdjustSoundSync"],
        Buds2Pro => &["SeamlessConnection", "StereoPan", "DoubleTapVolume", "DetectConversations", "TouchpadLock", "NoiseControlModeDualSide", "GamingMode", "BixbyWakeup", "ExtraClearCallSound@13", "AmbientExtraLoud@13", "AmbientSidetone@1", "AmbientCustomize", "NoiseControlsWithOneEarbud", "AdvancedTouchLock", "AdvancedTouchLockForCalls@1", "CallPathControl@1", "AdjustSoundSync"],
        BudsFe | BudsCore | Buds3Fe => &["SeamlessConnection", "StereoPan", "DoubleTapVolume", "TouchpadLock", "GamingMode", "BixbyWakeup", "AncNoiseReductionLevels", "AmbientSidetone", "AmbientCustomize", "NoiseControlsWithOneEarbud", "AdvancedTouchLock", "AdvancedTouchLockForCalls", "CallPathControl", "NoiseControlModeDualSide", "AdjustSoundSync"],
        Buds3 => &["SeamlessConnection", "StereoPan", "TouchpadLock", "GamingMode", "BixbyWakeup", "DoubleTapVolume", "AdvancedTouchLock", "AdvancedTouchLockForCalls", "NoiseControlsWithOneEarbud", "AmbientCustomize", "AmbientSidetone", "CallPathControl", "NoiseControlModeDualSide", "AdjustSoundSync"],
        Buds3Pro => &["SeamlessConnection", "StereoPan", "DoubleTapVolume", "DetectConversations", "TouchpadLock", "NoiseControlModeDualSide", "GamingMode", "BixbyWakeup", "AmbientExtraLoud", "AmbientSidetone", "AmbientCustomize", "NoiseControlsWithOneEarbud", "AdvancedTouchLock", "AdvancedTouchLockForCalls", "CallPathControl", "AdjustSoundSync"],
        Buds4 => &["SeamlessConnection", "StereoPan", "NoiseControlAdaptive", "AdaptiveVolume", "SirenDetect", "AutoPauseResume", "AdaptiveEq", "GamingMode", "BixbyWakeup", "DoubleTapVolume", "AdvancedTouchLock", "AdvancedTouchLockForCalls", "AdvancedTouchLockSwipe", "NoiseControlsWithOneEarbud", "AmbientCustomize", "AmbientSidetone", "CallPathControl", "NoiseControlModeDualSide", "AdjustSoundSync"],
        Buds4Pro => &["SeamlessConnection", "StereoPan", "DetectConversations", "NoiseControlAdaptive", "AdaptiveVolume", "SirenDetect", "AutoPauseResume", "AdaptiveEq", "NoiseControlModeDualSide", "GamingMode", "BixbyWakeup", "AmbientSidetone", "AmbientCustomize", "NoiseControlsWithOneEarbud", "AdvancedTouchLock", "AdvancedTouchLockForCalls", "AdvancedTouchLockSwipe", "CallPathControl", "AdjustSoundSync"],
    }
}

pub fn supports(model: Model, revision: u8, feature: &str) -> bool {
    features(model).iter().any(|f| match f.split_once('@') {
        Some((name, rev)) => name == feature && revision >= rev.parse::<u8>().unwrap_or(0),
        None => *f == feature,
    })
}

/// Unified noise-cycle bits used on D-Bus (the Buds4 wire format).
pub const CYCLE_AMBIENT: i32 = 1;
#[allow(dead_code)] // documents the wire bit; set by clients
pub const CYCLE_ADAPTIVE: i32 = 2;
pub const CYCLE_OFF: i32 = 4;
pub const CYCLE_ANC: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Bool,
    Int { min: i32, max: i32 },
}

/// Every key a client may see, with its type. Only keys the connected model
/// reported end up in `Settings::values`.
pub const KEYS: &[(&str, Kind)] = &[
    ("touchControls", Kind::Bool),
    ("touchSingleTap", Kind::Bool),
    ("touchDoubleTap", Kind::Bool),
    ("touchTripleTap", Kind::Bool),
    ("touchHold", Kind::Bool),
    ("touchSwipe", Kind::Bool),
    ("touchDoubleTapCall", Kind::Bool),
    ("touchHoldCall", Kind::Bool),
    // 1 voice assistant, 2 noise control, 3 volume, 4 Spotify
    ("touchHoldLeft", Kind::Int { min: 1, max: 4 }),
    ("touchHoldRight", Kind::Int { min: 1, max: 4 }),
    ("noiseCycleLeft", Kind::Int { min: 0, max: 15 }),
    ("noiseCycleRight", Kind::Int { min: 0, max: 15 }),
    ("doubleTapVolume", Kind::Bool),
    ("voiceWakeUp", Kind::Bool),
    ("seamlessConnection", Kind::Bool),
    ("gameMode", Kind::Bool),
    ("ancLevelHigh", Kind::Bool),
    // Buds4 Pro: noise cancelling strength, 0 = weakest (verified on hardware)
    ("ancLevel", Kind::Int { min: 0, max: 4 }),
    // 0 = fully left, 16 = centre, 32 = fully right
    ("stereoBalance", Kind::Int { min: 0, max: 32 }),
    ("detectConversations", Kind::Bool),
    // 0 = 5 s, 1 = 10 s, 2 = 15 s
    ("detectConversationsDuration", Kind::Int { min: 0, max: 2 }),
    ("noiseControlsWithOneEarbud", Kind::Bool),
    ("ambientCustom", Kind::Bool),
    ("ambientCustomLeft", Kind::Int { min: 0, max: 4 }),
    ("ambientCustomRight", Kind::Int { min: 0, max: 4 }),
    ("ambientCustomTone", Kind::Int { min: 0, max: 4 }),
    ("sidetone", Kind::Bool),
    ("callPathControl", Kind::Bool),
    ("extraClearCall", Kind::Bool),
    ("extraHighAmbient", Kind::Bool),
    ("autoPause", Kind::Bool),
    ("adaptiveEq", Kind::Bool),
    ("adaptiveVolume", Kind::Bool),
    ("sirenDetect", Kind::Bool),
];

pub fn kind(key: &str) -> Option<Kind> {
    KEYS.iter().find(|(k, _)| *k == key).map(|&(_, k)| k)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub values: BTreeMap<&'static str, i32>,
    revision: u8,
    /// Buds4 echoes these back in LOCK_TOUCHPAD; never changed by us.
    quick_launch: u8,
}

fn bit(b: u8, n: u8) -> i32 {
    ((b >> n) & 1) as i32
}

impl Settings {
    pub fn get(&self, key: &str) -> Option<i32> {
        self.values.get(key).copied()
    }

    fn put(&mut self, key: &'static str, v: i32) {
        self.values.insert(key, v);
    }

    /// Reads all settings from an EXTENDED_STATUS_UPDATED payload.
    pub fn parse(&mut self, model: Model, p: &[u8]) {
        if model == Model::BudsPlus || model == Model::BudsLive || p.len() < 25 {
            return; // older layouts: only the basics in model.rs
        }
        let mut s = Settings { revision: p[0], quick_launch: 1, ..Default::default() };
        let has = |f: &str| supports(model, p[0], f);
        let at = |i: usize| p.get(i).copied();

        if has("AdjustSoundSync") {
            s.put("gameMode", (p[8] == 1) as i32);
        }
        // Touch controls
        let t = p[10];
        if model == Model::Buds4 || model == Model::Buds4Pro {
            s.put("touchSingleTap", bit(t, 3));
            s.put("touchDoubleTap", bit(t, 2));
            s.put("touchTripleTap", bit(t, 1));
            s.put("touchHold", bit(t, 0));
            s.put("touchSwipe", bit(t, 6));
            s.put("touchDoubleTapCall", bit(t, 4));
            s.put("touchHoldCall", bit(t, 5));
            s.quick_launch = at(51).unwrap_or(1);
        } else if has("AdvancedTouchLock") {
            s.put("touchControls", bit(t, 7));
            s.put("touchSingleTap", bit(t, 3));
            s.put("touchDoubleTap", bit(t, 2));
            s.put("touchTripleTap", bit(t, 1));
            s.put("touchHold", bit(t, 0));
            if has("AdvancedTouchLockForCalls") {
                s.put("touchDoubleTapCall", bit(t, 4));
                s.put("touchHoldCall", bit(t, 5));
            }
        } else {
            s.put("touchControls", (t != 1) as i32);
        }
        s.put("touchHoldLeft", (p[11] >> 4) as i32);
        s.put("touchHoldRight", (p[11] & 0x0F) as i32);
        if has("BixbyWakeup") {
            s.put("voiceWakeUp", (p[13] == 1) as i32);
        }
        if has("SeamlessConnection") {
            s.put("seamlessConnection", (p[19] == 0) as i32);
        }
        // Touch-and-hold noise control cycle
        let c = p[21];
        if has("NoiseControlAdaptive") {
            s.put("noiseCycleRight", (c & 0x0F) as i32);
            s.put("noiseCycleLeft", (c >> 4) as i32);
        } else {
            let unify = |off: i32, amb: i32, anc: i32| off * CYCLE_OFF + amb * CYCLE_AMBIENT + anc * CYCLE_ANC;
            let right = unify(bit(c, 0), bit(c, 1), bit(c, 2));
            s.put("noiseCycleRight", right);
            s.put("noiseCycleLeft", if has("NoiseControlModeDualSide") { unify(bit(c, 4), bit(c, 5), bit(c, 6)) } else { right });
        }
        if has("AncNoiseReductionLevels") {
            s.put("ancLevelHigh", (p[24] == 1) as i32);
        }
        if model == Model::Buds4Pro {
            s.put("ancLevel", p[24].min(4) as i32);
        }

        let newer = !matches!(model, Model::BudsPro | Model::Buds2);
        if model == Model::BudsPro {
            if let Some(v) = at(26) { if has("DetectConversations") { s.put("detectConversations", (v == 1) as i32); } }
            if let Some(v) = at(27) { if has("DetectConversations") { s.put("detectConversationsDuration", (v.min(2)) as i32); } }
        }
        if model == Model::Buds2 {
            if let Some(v) = at(25) { s.put("stereoBalance", v as i32); }
            if let Some(v) = at(28) { if has("NoiseControlsWithOneEarbud") { s.put("noiseControlsWithOneEarbud", (v == 1) as i32); } }
        }
        if newer && p.len() > 34 {
            if has("StereoPan") { s.put("stereoBalance", p[25] as i32); }
            if has("DetectConversations") {
                s.put("detectConversations", (p[26] == 1) as i32);
                s.put("detectConversationsDuration", if p[27] > 2 { 1 } else { p[27] as i32 });
            }
            if has("NoiseControlsWithOneEarbud") { s.put("noiseControlsWithOneEarbud", (p[28] == 1) as i32); }
            if has("AmbientCustomize") {
                s.put("ambientCustom", (p[29] == 1) as i32);
                s.put("ambientCustomLeft", (p[30] >> 4) as i32);
                s.put("ambientCustomRight", (p[30] & 0x0F) as i32);
                s.put("ambientCustomTone", p[31] as i32);
            }
            if has("DoubleTapVolume") { s.put("doubleTapVolume", (p[32] == 1) as i32); }
            if has("AmbientSidetone") { s.put("sidetone", (p[33] == 1) as i32); }
            if has("CallPathControl") { s.put("callPathControl", (p[34] == 0) as i32); }

            // Model-specific tail after the shared block at 34..=40
            let (extra_clear, extra_high, auto_pause, adaptive_vol, siren, adaptive_eq) = match model {
                Model::Buds4 | Model::Buds4Pro => (Some(44), Some(45), Some(46), Some(50), Some(52), Some(49)),
                Model::Buds3 => (Some(43), Some(44), Some(45), Some(49), None, None),
                Model::Buds3Pro => (Some(43), Some(44), Some(45), Some(49), Some(52), None),
                Model::Buds2Pro if p[0] >= 13 => (Some(44), Some(45), None, None, None, None),
                _ => (None, None, None, None, None, None),
            };
            let mut flag = |key: &'static str, idx: Option<usize>, feature: Option<&str>| {
                if let (Some(i), true) = (idx, feature.is_none_or(&has)) {
                    if let Some(v) = at(i) {
                        s.put(key, (v == 1) as i32);
                    }
                }
            };
            flag("extraClearCall", extra_clear.filter(|_| model == Model::Buds2Pro), None);
            flag("extraHighAmbient", extra_high, Some("AmbientExtraLoud"));
            flag("autoPause", auto_pause, Some("AutoPauseResume"));
            flag("adaptiveVolume", adaptive_vol, Some("AdaptiveVolume"));
            flag("sirenDetect", siren, Some("SirenDetect"));
            flag("adaptiveEq", adaptive_eq, Some("AdaptiveEq"));
        }
        *self = s;
    }

    /// Messages that set `key` to `value`, given the current settings.
    pub fn encode(&self, model: Model, key: &str, value: i32) -> Result<Vec<Message>, String> {
        if self.get(key).is_none() {
            return Err(format!("{key} is not supported by these earbuds"));
        }
        match kind(key) {
            Some(Kind::Int { min, max }) if !(min..=max).contains(&value) => {
                return Err(format!("{key} must be between {min} and {max}"));
            }
            _ => {}
        }
        let mut next = self.clone();
        next.put(kind_key(key), value);
        let b = |v: bool| vec![v as u8];
        let one = |mid: u8, payload: Vec<u8>| Ok(vec![Message::new(mid, payload)]);
        let v = value != 0;
        match key {
            "touchControls" | "touchSingleTap" | "touchDoubleTap" | "touchTripleTap" | "touchHold" | "touchSwipe"
            | "touchDoubleTapCall" | "touchHoldCall" => {
                let g = |k: &str| next.get(k).unwrap_or(0) as u8;
                let payload = if model == Model::Buds4 || model == Model::Buds4Pro {
                    let dtc = g("touchDoubleTapCall");
                    vec![0, 1, g("touchSingleTap"), g("touchDoubleTap"), g("touchTripleTap"), g("touchHold"), dtc, g("touchHoldCall"), g("touchSwipe"), dtc, 1, self.quick_launch]
                } else if supports(model, self.revision, "AdvancedTouchLock") {
                    let mut p = vec![g("touchControls"), g("touchSingleTap"), g("touchDoubleTap"), g("touchTripleTap"), g("touchHold")];
                    if supports(model, self.revision, "AdvancedTouchLockForCalls") {
                        p.extend([g("touchDoubleTapCall"), g("touchHoldCall")]);
                    }
                    p
                } else {
                    b(g("touchControls") == 0)
                };
                one(msg::LOCK_TOUCHPAD, payload)
            }
            "touchHoldLeft" | "touchHoldRight" => one(
                msg::SET_TOUCHPAD_OPTION,
                vec![next.get("touchHoldLeft").unwrap_or(2) as u8, next.get("touchHoldRight").unwrap_or(2) as u8],
            ),
            "noiseCycleLeft" | "noiseCycleRight" => {
                let (l, r) = (next.get("noiseCycleLeft").unwrap_or(0), next.get("noiseCycleRight").unwrap_or(0));
                if (l as u32).count_ones() < 2 || (r as u32).count_ones() < 2 {
                    return Err("pick at least two modes to switch between".into());
                }
                let payload = if supports(model, self.revision, "NoiseControlAdaptive") {
                    vec![l as u8, r as u8]
                } else {
                    let side = |m: i32| -> Vec<u8> {
                        let (anc, amb, off) = (m & CYCLE_ANC != 0, m & CYCLE_AMBIENT != 0, m & CYCLE_OFF != 0);
                        if matches!(model, Model::Buds3 | Model::Buds3Pro | Model::Buds3Fe) {
                            vec![(anc as u8) * 8 + (off as u8) * 4]
                        } else {
                            vec![anc as u8, amb as u8, off as u8]
                        }
                    };
                    let mut p = side(l);
                    if supports(model, self.revision, "NoiseControlModeDualSide") {
                        p.extend(side(r));
                    }
                    p
                };
                one(msg::SET_TOUCH_AND_HOLD_NOISE_CONTROLS, payload)
            }
            "ambientCustom" | "ambientCustomLeft" | "ambientCustomRight" | "ambientCustomTone" => {
                let g = |k: &str| next.get(k).unwrap_or(0) as u8;
                one(msg::CUSTOMIZE_AMBIENT_SOUND, vec![g("ambientCustom"), g("ambientCustomLeft"), g("ambientCustomRight"), g("ambientCustomTone")])
            }
            "doubleTapVolume" => one(msg::OUTSIDE_DOUBLE_TAP, b(v)),
            "voiceWakeUp" => one(msg::SET_VOICE_WAKE_UP, b(v)),
            "seamlessConnection" => one(msg::SET_SEAMLESS_CONNECTION, b(!v)),
            "gameMode" => one(msg::ADJUST_SOUND_SYNC, b(v)),
            "ancLevelHigh" => one(msg::NOISE_REDUCTION_LEVEL, b(v)),
            "ancLevel" => one(msg::NOISE_REDUCTION_LEVEL, vec![value as u8]),
            "stereoBalance" => one(msg::SET_HEARING_ENHANCEMENTS, vec![value as u8]),
            "detectConversations" => one(msg::SET_DETECT_CONVERSATIONS, b(v)),
            "detectConversationsDuration" => one(msg::SET_DETECT_CONVERSATIONS_DURATION, vec![value as u8]),
            "noiseControlsWithOneEarbud" => one(msg::SET_ANC_WITH_ONE_EARBUD, b(v)),
            "sidetone" => one(msg::SET_SIDETONE, b(v)),
            "callPathControl" => one(msg::SET_CALL_PATH_CONTROL, b(!v)),
            "extraClearCall" => one(msg::EXTRA_CLEAR_SOUND_CALL, b(v)),
            "extraHighAmbient" => one(msg::EXTRA_HIGH_AMBIENT, b(v)),
            "autoPause" => one(msg::PAUSE_MEDIA_WHEN_ONE_BUD_REMOVED, b(v)),
            "adaptiveEq" => one(msg::ADAPTIVE_EQ_CONTROL, b(v)),
            "adaptiveVolume" => one(msg::ADAPTIVE_EQ_VOLUME_CONTROL, b(v)),
            "sirenDetect" => one(msg::UASC_SIREN_DETECT, b(v)),
            _ => Err(format!("unknown setting {key}")),
        }
    }

    /// Records a value the client just set, so it shows before the buds confirm.
    pub fn assume(&mut self, key: &str, value: i32) {
        self.put(kind_key(key), value);
    }
}

/// Maps a runtime key to the static key stored in the map.
fn kind_key(key: &str) -> &'static str {
    KEYS.iter().find(|(k, _)| *k == key).map(|&(k, _)| k).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    // EXTENDED_STATUS_UPDATED captured from a Buds4 Pro (revision 4)
    const BUDS4PRO: [u8; 62] = [
        0x04, 0x0d, 0x57, 0x55, 0x01, 0x01, 0x11, 0x00, 0x00, 0x01, 0xff, 0x22, 0x01, 0x00, 0x67, 0x01, 0x67, 0x01, 0x03,
        0x00, 0x04, 0x99, 0x00, 0x04, 0x04, 0x10, 0x00, 0x00, 0x00, 0x00, 0x11, 0x02, 0x00, 0x00, 0x00, 0x01, 0x00, 0x0e,
        0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x01, 0x00, 0x01, 0x00, 0x01, 0x01, 0x00, 0x01, 0x02, 0x00,
        0x00, 0x01, 0x00, 0x00, 0x01,
    ];

    #[test]
    fn parses_buds4_pro_capture() {
        let mut s = Settings::default();
        s.parse(Model::Buds4Pro, &BUDS4PRO);
        assert_eq!(s.get("touchSingleTap"), Some(1));
        assert_eq!(s.get("touchSwipe"), Some(1));
        assert_eq!(s.get("touchControls"), None);
        assert_eq!(s.get("touchHoldLeft"), Some(2));
        assert_eq!(s.get("noiseCycleLeft"), Some(CYCLE_AMBIENT | CYCLE_ANC));
        assert_eq!(s.get("noiseCycleRight"), Some(CYCLE_AMBIENT | CYCLE_ANC));
        assert_eq!(s.get("seamlessConnection"), Some(1));
        assert_eq!(s.get("stereoBalance"), Some(16));
        assert_eq!(s.get("autoPause"), Some(1));
        assert_eq!(s.get("adaptiveEq"), Some(1));
        assert_eq!(s.get("ancLevelHigh"), None);
        assert_eq!(s.get("ancLevel"), Some(4));
    }

    #[test]
    fn encodes_settings() {
        let mut s = Settings::default();
        s.parse(Model::Buds4Pro, &BUDS4PRO);
        let m = s.encode(Model::Buds4Pro, "seamlessConnection", 0).unwrap();
        assert_eq!(m, vec![Message::new(msg::SET_SEAMLESS_CONNECTION, [1])]);
        let m = s.encode(Model::Buds4Pro, "touchSwipe", 0).unwrap();
        assert_eq!(m[0].payload, vec![0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1]);
        let m = s.encode(Model::Buds4Pro, "touchHoldCall", 0).unwrap();
        assert_eq!(m[0].id, msg::LOCK_TOUCHPAD);
        assert_eq!(m[0].payload[7], 0);
        assert!(s.encode(Model::Buds4Pro, "noiseCycleLeft", CYCLE_ANC).is_err());
        assert!(s.encode(Model::Buds4Pro, "stereoBalance", 40).is_err());
        assert!(s.encode(Model::Buds4Pro, "ancLevelHigh", 1).is_err());
    }

    /// Truncated or garbage status messages must never panic, for any model.
    #[test]
    fn never_panics_on_short_or_odd_payloads() {
        use crate::model::Status;
        use crate::protocol::id;
        for model in Model::ALL {
            for len in 0..80 {
                for fill in [0x00u8, 0x01, 0xFF] {
                    let mut p = vec![fill; len];
                    for (i, b) in BUDS4PRO.iter().enumerate().take(len.min(BUDS4PRO.len())) {
                        if fill == 0x01 { p[i] = *b; }
                    }
                    let mut s = Settings::default();
                    s.parse(model, &p);
                    for (key, _) in KEYS {
                        for v in [-1, 0, 1, 2, 9, 16, 99] {
                            let _ = s.encode(model, key, v);
                        }
                    }
                    let mut st = Status::unknown();
                    for mid in [id::STATUS_UPDATED, id::EXTENDED_STATUS_UPDATED, id::NOISE_CONTROLS_UPDATE] {
                        st.apply(model, &Message::new(mid, p.clone()));
                    }
                }
            }
        }
    }
}
