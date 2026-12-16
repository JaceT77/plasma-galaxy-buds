//! BlueZ glue on the system bus: find the paired earbuds and get an RFCOMM
//! socket from BlueZ through an org.bluez.Profile1 client profile, the same
//! way GalaxyBudsClient does on Linux. No SDP lookup or channel numbers needed.

use crate::model::{Model, UUID_SPP_NEW, UUID_SPP_STANDARD};
use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use tokio::sync::{mpsc, Notify};
use zbus::zvariant::{self, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{fdo, interface, Connection};

pub struct NewConnection {
    pub device: OwnedObjectPath,
    pub fd: OwnedFd,
}

struct Profile {
    tx: mpsc::Sender<NewConnection>,
    /// Poked when BlueZ asks us to close the link; the session then drops the socket.
    release: Arc<Notify>,
}

#[interface(name = "org.bluez.Profile1")]
impl Profile {
    async fn release(&self) {}

    async fn new_connection(
        &self,
        device: OwnedObjectPath,
        fd: zvariant::OwnedFd,
        _props: HashMap<String, OwnedValue>,
    ) {
        log::info!("BlueZ handed over RFCOMM socket for {}", device.as_str());
        let _ = self.tx.send(NewConnection { device, fd: fd.into() }).await;
    }

    async fn request_disconnection(&self, device: OwnedObjectPath) {
        log::info!("BlueZ requested disconnection of {}", device.as_str());
        self.release.notify_one();
    }
}

/// Registers a client profile for both SPP service UUIDs.
pub async fn register_profiles(
    sys: &Connection,
    tx: mpsc::Sender<NewConnection>,
    release: Arc<Notify>,
) -> zbus::Result<()> {
    let manager = zbus::Proxy::new(sys, "org.bluez", "/org/bluez", "org.bluez.ProfileManager1").await?;
    for (suffix, uuid) in [("spp_new", UUID_SPP_NEW), ("spp_standard", UUID_SPP_STANDARD)] {
        let path = format!("/org/kde/GalaxyBuds/profile/{suffix}");
        sys.object_server().at(path.as_str(), Profile { tx: tx.clone(), release: release.clone() }).await?;
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("Name", Value::from("Galaxy Buds for KDE"));
        opts.insert("Role", Value::from("client"));
        opts.insert("AutoConnect", Value::from(false));
        let obj = ObjectPath::try_from(path.as_str())?;
        let _ = manager.call_method("UnregisterProfile", &(&obj,)).await;
        manager.call_method("RegisterProfile", &(&obj, uuid, opts)).await?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub path: OwnedObjectPath,
    pub name: String,
    pub address: String,
    pub connected: bool,
    pub model: Model,
}

/// Paired earbuds, the connected ones first.
pub async fn find_buds(
    sys: &Connection,
    want_address: Option<&str>,
    model_override: Option<Model>,
) -> zbus::Result<Vec<Candidate>> {
    let om = fdo::ObjectManagerProxy::builder(sys)
        .destination("org.bluez")?
        .path("/")?
        .build()
        .await?;
    let mut found = Vec::new();
    for (path, ifaces) in om.get_managed_objects().await? {
        let Some(dev) = ifaces.get("org.bluez.Device1") else { continue };
        let get_str = |k: &str| dev.get(k).and_then(|v| String::try_from(v.clone()).ok()).unwrap_or_default();
        let get_bool = |k: &str| dev.get(k).and_then(|v| bool::try_from(v).ok()).unwrap_or(false);
        let address = get_str("Address");
        if let Some(want) = want_address {
            if !address.eq_ignore_ascii_case(want) {
                continue;
            }
        } else if !get_bool("Paired") {
            continue;
        }
        let name = Some(get_str("Alias")).filter(|s| !s.is_empty()).unwrap_or_else(|| get_str("Name"));
        let uuids: Vec<String> = dev
            .get("UUIDs")
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .unwrap_or_default();
        let has_spp = uuids.iter().any(|u| {
            u.eq_ignore_ascii_case(UUID_SPP_NEW) || u.eq_ignore_ascii_case(UUID_SPP_STANDARD)
        });
        let model = model_override.or_else(|| Model::detect(&name, &uuids));
        let Some(model) = model else { continue };
        if !has_spp && want_address.is_none() {
            continue;
        }
        found.push(Candidate { path, name, address, connected: get_bool("Connected"), model });
    }
    found.sort_by_key(|c| !c.connected);
    Ok(found)
}

/// Asks BlueZ to open the vendor SPP channel; the socket arrives via Profile1.NewConnection.
pub async fn connect_profile(sys: &Connection, device: &OwnedObjectPath, uuid: &str) -> zbus::Result<()> {
    let dev = zbus::Proxy::new(sys, "org.bluez", device.as_str(), "org.bluez.Device1").await?;
    match dev.call_method("ConnectProfile", &(uuid,)).await {
        Ok(_) => Ok(()),
        Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.bluez.Error.AlreadyConnected" => Ok(()),
        Err(e) => Err(e),
    }
}
