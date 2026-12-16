//! Supported models, what each can do, and how their status messages are laid out.
//! Offsets come from GalaxyBudsClient's StatusUpdateDecoder / ExtendedStatusUpdateDecoder.

use crate::protocol::{id, Message};

pub const UUID_SPP_STANDARD: &str = "00001101-0000-1000-8000-00805f9b34fb";
pub const UUID_SPP_NEW: &str = "2e73a4ad-332d-41fc-90e2-16bef06523f2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    BudsPlus,
    BudsLive,
    BudsPro,
    Buds2,
    Buds2Pro,
    BudsFe,
    BudsCore,
    Buds3,
    Buds3Pro,
    Buds3Fe,
    Buds4,
    Buds4Pro,
}

/// How noise control is switched on this model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseControl {
    /// Buds+: ambient sound on/off only
    AmbientToggle,
    /// Buds Live: ANC on/off only
    AncToggle,
    /// Buds Pro and newer: NOISE_CONTROLS with a mode byte
    Modes { adaptive: bool },
}

/// Mode byte values used by NOISE_CONTROLS / NOISE_CONTROLS_UPDATE.
pub const MODE_OFF: u8 = 0;
pub const MODE_ANC: u8 = 1;
pub const MODE_AMBIENT: u8 = 2;
pub const MODE_ADAPTIVE: u8 = 3;

pub fn mode_name(mode: u8) -> &'static str {
    match mode {
        MODE_ANC => "anc",
        MODE_AMBIENT => "ambient",
        MODE_ADAPTIVE => "adaptive",
        _ => "off",
    }
}

pub fn mode_from_name(name: &str) -> Option<u8> {
    Some(match name {
        "off" => MODE_OFF,
        "anc" => MODE_ANC,
        "ambient" => MODE_AMBIENT,
        "adaptive" => MODE_ADAPTIVE,
        _ => return None,
    })
}

impl Model {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [Model; 12] = [
        Model::BudsPlus, Model::BudsLive, Model::BudsPro, Model::Buds2, Model::Buds2Pro, Model::BudsFe,
        Model::BudsCore, Model::Buds3, Model::Buds3Pro, Model::Buds3Fe, Model::Buds4, Model::Buds4Pro,
    ];

    /// Most specific names first, so "Buds2 Pro" is not taken for "Buds2".
    const BY_NAME: &'static [(&'static str, Model)] = &[
        ("buds4 pro", Model::Buds4Pro),
        ("buds4", Model::Buds4),
        ("buds3 pro", Model::Buds3Pro),
        ("buds3 fe", Model::Buds3Fe),
        ("buds3", Model::Buds3),
        ("buds2 pro", Model::Buds2Pro),
        ("buds2", Model::Buds2),
        ("buds pro", Model::BudsPro),
        ("buds live", Model::BudsLive),
        ("buds fe", Model::BudsFe),
        ("buds core", Model::BudsCore),
        ("buds+", Model::BudsPlus),
    ];

    /// Guess the model from the Bluetooth name and advertised services.
    pub fn detect(name: &str, uuids: &[String]) -> Option<Model> {
        let lower = name.to_lowercase();
        if let Some(&(_, m)) = Self::BY_NAME.iter().find(|(pat, _)| lower.contains(pat)) {
            return Some(m);
        }
        // Buds2 and newer can be renamed; they all carry the new SPP service.
        if uuids.iter().any(|u| u.eq_ignore_ascii_case(UUID_SPP_NEW)) {
            return Some(Model::Buds2);
        }
        None
    }

    pub fn from_override(s: &str) -> Option<Model> {
        let lower = s.to_lowercase().replace(['-', '_'], " ");
        Self::BY_NAME.iter().find(|(pat, _)| *pat == lower).map(|&(_, m)| m)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Model::BudsPlus => "Galaxy Buds+",
            Model::BudsLive => "Galaxy Buds Live",
            Model::BudsPro => "Galaxy Buds Pro",
            Model::Buds2 => "Galaxy Buds2",
            Model::Buds2Pro => "Galaxy Buds2 Pro",
            Model::BudsFe => "Galaxy Buds FE",
            Model::BudsCore => "Galaxy Buds Core",
            Model::Buds3 => "Galaxy Buds3",
            Model::Buds3Pro => "Galaxy Buds3 Pro",
            Model::Buds3Fe => "Galaxy Buds3 FE",
            Model::Buds4 => "Galaxy Buds4",
            Model::Buds4Pro => "Galaxy Buds4 Pro",
        }
    }

    pub fn service_uuid(self) -> &'static str {
        match self {
            Model::BudsPlus | Model::BudsLive | Model::BudsPro => UUID_SPP_STANDARD,
            _ => UUID_SPP_NEW,
        }
    }

    pub fn noise_control(self) -> NoiseControl {
        match self {
            Model::BudsPlus => NoiseControl::AmbientToggle,
            Model::BudsLive => NoiseControl::AncToggle,
            Model::Buds4 | Model::Buds4Pro => NoiseControl::Modes { adaptive: true },
            _ => NoiseControl::Modes { adaptive: false },
        }
    }

    pub fn noise_modes(self) -> Vec<String> {
        let v: &[&str] = match self.noise_control() {
            NoiseControl::AmbientToggle => &["off", "ambient"],
            NoiseControl::AncToggle => &["off", "anc"],
            NoiseControl::Modes { adaptive: false } => &["off", "anc", "ambient"],
            NoiseControl::Modes { adaptive: true } => &["off", "anc", "ambient", "adaptive"],
        };
        v.iter().map(|s| s.to_string()).collect()
    }

    pub fn ambient_volume_max(self) -> i32 {
        match self {
            // Buds4 Pro has no ambient level; its level byte is ANC strength (see settings.rs)
            Model::BudsLive | Model::Buds4Pro => 0,
            Model::BudsPro => 3,
            _ => 2,
        }
    }

    pub fn has_charging_state(self) -> bool {
        !matches!(self, Model::BudsPlus | Model::BudsLive | Model::BudsPro)
    }

    /// Message that switches noise control to `mode`, if this model can.
    pub fn noise_message(self, mode: u8) -> Option<Message> {
        match self.noise_control() {
            NoiseControl::AmbientToggle => match mode {
                MODE_OFF | MODE_AMBIENT => Some(Message::new(id::SET_AMBIENT_MODE, [(mode == MODE_AMBIENT) as u8])),
                _ => None,
            },
            NoiseControl::AncToggle => match mode {
                MODE_OFF | MODE_ANC => Some(Message::new(id::SET_NOISE_REDUCTION, [(mode == MODE_ANC) as u8])),
                _ => None,
            },
            NoiseControl::Modes { adaptive } => match mode {
                MODE_OFF | MODE_ANC | MODE_AMBIENT => Some(Message::new(id::NOISE_CONTROLS, [mode])),
                MODE_ADAPTIVE if adaptive => Some(Message::new(id::NOISE_CONTROLS, [mode])),
                _ => None,
            },
        }
    }
}

/// Where an earbud is. Values from PlacementStates upstream.
pub fn placement_name(v: u8) -> &'static str {
    match v {
        1 => "wearing",
        2 => "idle",
        3 => "case",
        _ => "disconnected",
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Status {
    pub battery_left: i32,
    pub battery_right: i32,
    pub battery_case: i32,
    pub charging_left: bool,
    pub charging_right: bool,
    pub charging_case: bool,
    pub placement_left: String,
    pub placement_right: String,
    pub noise_mode: String,
    pub equalizer_preset: i32,
    pub ambient_volume: i32,
}

impl Status {
    pub fn unknown() -> Self {
        Self {
            battery_left: -1,
            battery_right: -1,
            battery_case: -1,
            placement_left: "disconnected".into(),
            placement_right: "disconnected".into(),
            noise_mode: "off".into(),
            ..Default::default()
        }
    }

    /// Applies one incoming message. Returns false if it was not a status message
    /// or too short to read safely.
    pub fn apply(&mut self, model: Model, msg: &Message) -> bool {
        let p = &msg.payload;
        match msg.id {
            id::STATUS_UPDATED if p.len() >= 7 => {
                self.battery_left = p[1] as i32;
                self.battery_right = p[2] as i32;
                self.set_placement(p[5]);
                self.battery_case = valid_battery(p[6]);
                if model.has_charging_state() && p.len() >= 8 {
                    self.set_charging(p[7]);
                }
                true
            }
            id::EXTENDED_STATUS_UPDATED if p.len() >= 8 => {
                self.battery_left = p[2] as i32;
                self.battery_right = p[3] as i32;
                self.set_placement(p[6]);
                self.battery_case = valid_battery(p[7]);
                if model == Model::BudsPlus {
                    if p.len() > 11 {
                        self.noise_mode = if p[8] != 0 { "ambient" } else { "off" }.into();
                        self.ambient_volume = p[9] as i32;
                        self.equalizer_preset = p[11] as i32;
                    }
                } else if p.len() > 12 {
                    self.equalizer_preset = p[9] as i32;
                    self.noise_mode = if model == Model::BudsLive {
                        if p[12] == 1 { "anc" } else { "off" }
                    } else {
                        mode_name(p[12])
                    }
                    .into();
                    if model != Model::BudsLive && p.len() > 23 {
                        self.ambient_volume = p[23] as i32;
                    }
                }
                true
            }
            id::NOISE_CONTROLS_UPDATE if !p.is_empty() => {
                self.noise_mode = mode_name(p[0]).into();
                true
            }
            _ => false,
        }
    }

    fn set_placement(&mut self, b: u8) {
        self.placement_left = placement_name(b >> 4).into();
        self.placement_right = placement_name(b & 0x0F).into();
    }

    fn set_charging(&mut self, b: u8) {
        self.charging_left = b & (1 << 4) != 0;
        self.charging_right = b & (1 << 2) != 0;
        self.charging_case = b & 1 != 0;
    }
}

fn valid_battery(v: u8) -> i32 {
    if v <= 100 { v as i32 } else { -1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_specific_names_first() {
        assert_eq!(Model::detect("Jace's Buds4 Pro", &[]), Some(Model::Buds4Pro));
        assert_eq!(Model::detect("Galaxy Buds2 Pro (1A2B)", &[]), Some(Model::Buds2Pro));
        assert_eq!(Model::detect("Galaxy Buds2 (1A2B)", &[]), Some(Model::Buds2));
        assert_eq!(Model::detect("Headphones", &[UUID_SPP_NEW.to_uppercase()]), Some(Model::Buds2));
        assert_eq!(Model::detect("Headphones", &[]), None);
        assert_eq!(Model::from_override("buds4-pro"), Some(Model::Buds4Pro));
    }

    #[test]
    fn parses_status_update() {
        let mut s = Status::unknown();
        let msg = Message::new(id::STATUS_UPDATED, [1, 80, 75, 1, 0, 0x13, 55, 0b0001_0001]);
        assert!(s.apply(Model::Buds2Pro, &msg));
        assert_eq!((s.battery_left, s.battery_right, s.battery_case), (80, 75, 55));
        assert_eq!((s.placement_left.as_str(), s.placement_right.as_str()), ("wearing", "case"));
        assert!(s.charging_left && !s.charging_right && s.charging_case);
    }

    #[test]
    fn noise_messages_per_model() {
        assert_eq!(Model::Buds2.noise_message(MODE_ADAPTIVE), None);
        assert_eq!(Model::Buds4Pro.noise_message(MODE_ADAPTIVE), Some(Message::new(id::NOISE_CONTROLS, [3])));
        assert_eq!(Model::BudsLive.noise_message(MODE_ANC), Some(Message::new(id::SET_NOISE_REDUCTION, [1])));
        assert_eq!(Model::BudsPlus.noise_message(MODE_ANC), None);
    }
}
