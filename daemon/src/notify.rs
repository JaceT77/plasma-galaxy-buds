//! Desktop notifications (org.freedesktop.Notifications) for low earbud batteries.

use crate::model::Status;
use std::collections::HashMap;
use zbus::zvariant::Value;

/// Warn at or below this level; warn again only after rising above REARM.
const LOW: i32 = 15;
const REARM: i32 = 25;

/// Remembers which earbuds were already warned about in this session.
#[derive(Default)]
pub struct LowBattery {
    warned_left: bool,
    warned_right: bool,
}

impl LowBattery {
    /// Earbuds that just became low, as (side label, percent).
    pub fn check(&mut self, s: &Status) -> Vec<(&'static str, i32)> {
        let mut out = Vec::new();
        let mut one = |warned: &mut bool, pct: i32, charging: bool, worn: bool, side| {
            if pct < 0 {
                return;
            }
            if pct > REARM || charging {
                *warned = false;
            } else if pct <= LOW && worn && !*warned {
                *warned = true;
                out.push((side, pct));
            }
        };
        one(&mut self.warned_left, s.battery_left, s.charging_left, s.placement_left != "case", "left");
        one(&mut self.warned_right, s.battery_right, s.charging_right, s.placement_right != "case", "right");
        out
    }
}

/// Fire-and-forget notification; failures are only logged.
pub fn low_battery(bus: &zbus::Connection, device: &str, side: &'static str, pct: i32) {
    let bus = bus.clone();
    let summary = format!("{device}: {side} earbud battery low");
    let body = format!("The {side} earbud is at {pct}%. Put it in the case to charge.");
    tokio::spawn(async move {
        let result = async {
            let proxy = zbus::Proxy::new(
                &bus,
                "org.freedesktop.Notifications",
                "/org/freedesktop/Notifications",
                "org.freedesktop.Notifications",
            )
            .await?;
            let mut hints: HashMap<&str, Value> = HashMap::new();
            hints.insert("urgency", Value::from(1u8));
            hints.insert("desktop-entry", Value::from("kcm_galaxybuds"));
            proxy
                .call_method(
                    "Notify",
                    &("Galaxy Buds", 0u32, "battery-caution", summary.as_str(), body.as_str(), Vec::<&str>::new(), hints, -1i32),
                )
                .await?;
            zbus::Result::Ok(())
        }
        .await;
        if let Err(e) = result {
            log::warn!("could not show low battery notification: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(l: i32, r: i32) -> Status {
        Status { battery_left: l, battery_right: r, placement_left: "wearing".into(), placement_right: "wearing".into(), ..Status::unknown() }
    }

    #[test]
    fn warns_once_until_recharged() {
        let mut lb = LowBattery::default();
        assert!(lb.check(&status(50, 50)).is_empty());
        assert_eq!(lb.check(&status(15, 40)), vec![("left", 15)]);
        assert!(lb.check(&status(12, 40)).is_empty());
        assert!(lb.check(&status(30, 40)).is_empty());
        assert_eq!(lb.check(&status(14, 10)), vec![("left", 14), ("right", 10)]);
        assert!(lb.check(&status(-1, -1)).is_empty());
    }
}
