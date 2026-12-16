# Galaxy Buds for KDE

Samsung Galaxy Buds in KDE Plasma: battery per earbud and case, noise control,
ambient level, equalizer and find-my-earbuds, in **System Settings** and the
**Control Center** tray widget ([plasma-control-center](https://github.com/JaceT77/plasma-control-center)).

Protocol knowledge is ported from
[GalaxyBudsClient](https://github.com/timschneeb/GalaxyBudsClient) (GPL-3.0).

```
System Settings (KCM, C++/QML)  plasma-control-center BudsCard.qml
              \                        /
         import org.kde.galaxybuds  (C++ QML module: BudsClient)
                        |  session D-Bus: org.kde.GalaxyBuds1
                galaxybudsd  (Rust, systemd user service)
                        |  BlueZ Profile1 → RFCOMM socket
                   Galaxy Buds
```

| Path | What |
|---|---|
| `daemon/` | Rust daemon: protocol, model table, BlueZ glue, D-Bus service |
| `frontend/qml/` | `BudsClient` QML singleton wrapping the D-Bus service |
| `frontend/kcm/` | System Settings module `kcm_galaxybuds` (Hardware category) |
| `data/` | D-Bus activation file, systemd user unit, interface XML |

## Install (Kubuntu)

```sh
./install.sh --deps   # first time: installs build dependencies, then builds and installs
./install.sh          # later rebuilds
```

Then open *System Settings → Galaxy Buds* or run `kcmshell6 kcm_galaxybuds`.
For the tray card, reinstall the Control Center widget (`../plasma-control-center/install.sh`).

## Daemon only

```sh
cd daemon && cargo run -- --help
RUST_LOG=debug cargo run                     # first paired, connected Buds
cargo run -- --address AA:BB:CC:DD:EE:FF --model buds4-pro
busctl --user introspect org.kde.GalaxyBuds /org/kde/GalaxyBuds
busctl --user call org.kde.GalaxyBuds /org/kde/GalaxyBuds org.kde.GalaxyBuds1 SetNoiseControlMode s anc
```

## Tray (Control Center widget)

The card in the Control Center popup shows battery per earbud and case, where
the earbuds are, noise control with its strength or ambient level, equalizer,
game mode and a ring button. *Galaxy Buds* can also be added as a panel icon
(widget settings → Panel icons), optionally with the lower earbud's percentage.

## Reliability

- Waits for BlueZ at login and re-registers when bluetoothd restarts.
- Reconnects on its own after the link drops, backing off from 2 s to 60 s.
- Closes the link when BlueZ asks (Profile1.RequestDisconnection).
- Low battery notification once per earbud (at 15 %, again after recharging).
- Unit tests feed every model truncated and garbage status messages: no panics.

```sh
cd daemon && cargo test && cargo clippy --all-targets
```

## Supported

Buds+, Live, Pro, Buds2, Buds2 Pro, FE, Core, Buds3, Buds3 Pro, Buds3 FE, Buds4, Buds4 Pro.
Not yet: the original Galaxy Buds (2019, legacy framing), custom EQ, fit test
and firmware updates. Tested on Buds4 Pro; noise cancelling levels are
Buds4 Pro only (found on hardware, not in GalaxyBudsClient).
