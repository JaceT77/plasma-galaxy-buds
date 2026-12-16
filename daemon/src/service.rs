//! org.kde.GalaxyBuds1 on the session bus. The KCM, the tray card and any
//! script talk to the earbuds through this interface only.

use crate::model::{self, Model, Status};
use crate::settings::{self, Kind, Settings};
use std::collections::HashMap;
use zbus::zvariant::{OwnedValue, Value};
use crate::protocol::{id, Message};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, Notify};
use zbus::object_server::InterfaceRef;
use zbus::{fdo, interface};

pub const BUS_NAME: &str = "org.kde.GalaxyBuds";
pub const OBJECT_PATH: &str = "/org/kde/GalaxyBuds";

#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub connected: bool,
    pub name: String,
    pub address: String,
    pub model: Option<Model>,
    pub status: Status,
    pub settings: Settings,
}

pub struct Shared {
    pub info: Info,
    pub tx: Option<mpsc::UnboundedSender<Message>>,
}

pub type SharedRef = Arc<Mutex<Shared>>;

/// Locks the shared state. A panic elsewhere must not take the daemon down
/// with a poisoned lock, so poisoning is ignored.
pub fn lock(shared: &SharedRef) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn new_shared() -> SharedRef {
    Arc::new(Mutex::new(Shared {
        info: Info { connected: false, name: String::new(), address: String::new(), model: None, status: Status::unknown(), settings: Settings::default() },
        tx: None,
    }))
}

pub struct BudsService {
    pub shared: SharedRef,
    /// Poked after every state change; `publish_changes` turns it into signals.
    pub changed: Arc<Notify>,
}

impl BudsService {
    fn info(&self) -> Info {
        lock(&self.shared).info.clone()
    }

    /// Sends to the earbuds and applies `update` right away so every client sees
    /// the change without waiting for the next status message.
    fn send(&self, msg: Message, update: impl FnOnce(&mut Status)) -> fdo::Result<()> {
        let mut s = lock(&self.shared);
        let tx = s.tx.as_ref().ok_or_else(|| fdo::Error::Failed("Earbuds are not connected".into()))?;
        tx.send(msg).map_err(|_| fdo::Error::Failed("Connection closed".into()))?;
        update(&mut s.info.status);
        self.changed.notify_one();
        Ok(())
    }

    fn current_model(&self) -> fdo::Result<Model> {
        lock(&self.shared).info.model.ok_or_else(|| fdo::Error::Failed("No earbuds found".into()))
    }
}

#[interface(name = "org.kde.GalaxyBuds1")]
impl BudsService {
    #[zbus(property)]
    fn connected(&self) -> bool { self.info().connected }
    #[zbus(property)]
    fn device_name(&self) -> String { self.info().name }
    #[zbus(property)]
    fn address(&self) -> String { self.info().address }
    #[zbus(property)]
    fn model(&self) -> String { self.info().model.map(|m| m.display_name().to_string()).unwrap_or_default() }
    #[zbus(property)]
    fn battery_left(&self) -> i32 { self.info().status.battery_left }
    #[zbus(property)]
    fn battery_right(&self) -> i32 { self.info().status.battery_right }
    #[zbus(property)]
    fn battery_case(&self) -> i32 { self.info().status.battery_case }
    #[zbus(property)]
    fn charging_left(&self) -> bool { self.info().status.charging_left }
    #[zbus(property)]
    fn charging_right(&self) -> bool { self.info().status.charging_right }
    #[zbus(property)]
    fn charging_case(&self) -> bool { self.info().status.charging_case }
    #[zbus(property)]
    fn placement_left(&self) -> String { self.info().status.placement_left }
    #[zbus(property)]
    fn placement_right(&self) -> String { self.info().status.placement_right }
    #[zbus(property)]
    fn noise_control_mode(&self) -> String { self.info().status.noise_mode }
    #[zbus(property)]
    fn noise_control_modes(&self) -> Vec<String> { self.info().model.map(|m| m.noise_modes()).unwrap_or_default() }
    /// 0 = off, 1..=5 = Bass boost, Soft, Dynamic, Clear, Treble boost
    #[zbus(property)]
    fn equalizer_preset(&self) -> i32 { self.info().status.equalizer_preset }
    #[zbus(property)]
    fn ambient_volume(&self) -> i32 { self.info().status.ambient_volume }
    #[zbus(property)]
    fn ambient_volume_max(&self) -> i32 { self.info().model.map(|m| m.ambient_volume_max()).unwrap_or(0) }

    /// "off", "anc", "ambient" or "adaptive", as listed in NoiseControlModes.
    async fn set_noise_control_mode(&self, mode: String) -> fdo::Result<()> {
        let model = self.current_model()?;
        let msg = model::mode_from_name(&mode)
            .and_then(|m| model.noise_message(m))
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("{mode} is not supported by these earbuds")))?;
        self.send(msg, |s| s.noise_mode = mode)
    }

    async fn set_equalizer_preset(&self, preset: i32) -> fdo::Result<()> {
        if !(0..=5).contains(&preset) {
            return Err(fdo::Error::InvalidArgs("preset must be 0..5".into()));
        }
        self.send(Message::new(id::EQUALIZER, [preset as u8]), |s| s.equalizer_preset = preset)
    }

    async fn set_ambient_volume(&self, volume: i32) -> fdo::Result<()> {
        let max = self.current_model()?.ambient_volume_max();
        if !(0..=max).contains(&volume) {
            return Err(fdo::Error::InvalidArgs(format!("volume must be 0..{max}")));
        }
        self.send(Message::new(id::AMBIENT_VOLUME, [volume as u8]), |s| s.ambient_volume = volume)
    }

    /// Every device setting the connected model reports, by key. Booleans are
    /// `b`, numbers `i`. See settings.rs for keys and ranges.
    #[zbus(property)]
    fn settings(&self) -> HashMap<String, OwnedValue> {
        let info = self.info();
        info.settings
            .values
            .iter()
            .filter_map(|(k, &v)| {
                let value = match settings::kind(k)? {
                    Kind::Bool => Value::from(v != 0),
                    Kind::Int { .. } => Value::from(v),
                };
                Some((k.to_string(), value.try_to_owned().ok()?))
            })
            .collect()
    }

    /// Changes one entry of Settings.
    async fn set_setting(&self, key: String, value: Value<'_>) -> fdo::Result<()> {
        let v = match value {
            Value::Bool(b) => b as i32,
            Value::I32(i) => i,
            Value::U32(u) => u as i32,
            Value::I64(i) => i as i32,
            Value::U8(u) => u as i32,
            Value::Value(inner) => return Box::pin(self.set_setting(key, *inner)).await,
            other => return Err(fdo::Error::InvalidArgs(format!("unsupported value type {}", other.value_signature()))),
        };
        let mut s = lock(&self.shared);
        let model = s.info.model.ok_or_else(|| fdo::Error::Failed("No earbuds found".into()))?;
        let msgs = s.info.settings.encode(model, &key, v).map_err(fdo::Error::InvalidArgs)?;
        let tx = s.tx.clone().ok_or_else(|| fdo::Error::Failed("Earbuds are not connected".into()))?;
        for m in msgs {
            tx.send(m).map_err(|_| fdo::Error::Failed("Connection closed".into()))?;
        }
        s.info.settings.assume(&key, v);
        self.changed.notify_one();
        Ok(())
    }

    /// Debugging aid: sends one raw message (id + payload) to the earbuds.
    async fn send_raw(&self, msg_id: u8, payload: Vec<u8>) -> fdo::Result<()> {
        self.send(Message::new(msg_id, payload), |_| {})
    }

    /// Makes both earbuds beep, or stops them.
    async fn find_my_buds(&self, start: bool) -> fdo::Result<()> {
        let msg_id = if start { id::FIND_MY_EARBUDS_START } else { id::FIND_MY_EARBUDS_STOP };
        self.send(Message::new(msg_id, []), |_| {})
    }
}

/// Runs forever: after each poke, emits PropertiesChanged for what differs
/// from the last published state.
pub async fn publish_changes(iface: InterfaceRef<BudsService>, changed: Arc<Notify>) {
    let mut last = iface.get().await.info();
    loop {
        changed.notified().await;
        let new = iface.get().await.info();
        if new == last {
            continue;
        }
        if let Err(e) = emit_diff(&iface, &last, &new).await {
            log::warn!("emitting property changes failed: {e}");
        }
        last = new;
    }
}

async fn emit_diff(iface: &InterfaceRef<BudsService>, old: &Info, new: &Info) -> zbus::Result<()> {
    let e = iface.signal_emitter();
    let s = iface.get().await;
    macro_rules! emit {
        ($cond:expr, $sig:ident) => {
            if $cond {
                s.$sig(e).await?;
            }
        };
    }
    let (o, n) = (&old.status, &new.status);
    emit!(old.connected != new.connected, connected_changed);
    emit!(old.name != new.name, device_name_changed);
    emit!(old.address != new.address, address_changed);
    if old.model != new.model {
        s.model_changed(e).await?;
        s.noise_control_modes_changed(e).await?;
        s.ambient_volume_max_changed(e).await?;
    }
    emit!(o.battery_left != n.battery_left, battery_left_changed);
    emit!(o.battery_right != n.battery_right, battery_right_changed);
    emit!(o.battery_case != n.battery_case, battery_case_changed);
    emit!(o.charging_left != n.charging_left, charging_left_changed);
    emit!(o.charging_right != n.charging_right, charging_right_changed);
    emit!(o.charging_case != n.charging_case, charging_case_changed);
    emit!(o.placement_left != n.placement_left, placement_left_changed);
    emit!(o.placement_right != n.placement_right, placement_right_changed);
    emit!(o.noise_mode != n.noise_mode, noise_control_mode_changed);
    emit!(o.equalizer_preset != n.equalizer_preset, equalizer_preset_changed);
    emit!(o.ambient_volume != n.ambient_volume, ambient_volume_changed);
    emit!(old.settings != new.settings, settings_changed);
    Ok(())
}
