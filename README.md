# VSD - Sonar (`Sonar Volume & Switcher`)

**English** | [Español](README.es.md)

A native **Rust** plugin for **VSD Craft / StreamDock** (tested on the M18) that gives you complete, low-overhead control over **SteelSeries Sonar** — including **live volume bars/percentages**, **one-press Windows default output switching**, **animated GIF support**, **bilingual UI (EN/ES)**, and **6 ready-to-use actions**.

---

## Why this plugin?

Most StreamDock plugins for SteelSeries Sonar let you mute or switch devices, but **they don't show the actual volume** of each channel on the button.

With **VSD - Sonar**:
1. See the real-time volume (bar and/or percentage) of **Gaming**, **Chat (VoiceChat)**, **Media**, or **Aux** right on your M18.
2. **Press** a channel button → Windows switches its default playback device to that Sonar virtual channel.
3. Adjust volume instantly with your **keyboard's physical volume wheel** — without opening the SteelSeries GG GUI.

The button matching the active Windows default output is highlighted with a customizable border so you always know which channel your wheel controls.

---

## Actions (v0.2.0)

| Action | Description |
| --- | --- |
| **Sonar Channel Volume & Switch** | Displays live volume (bar + percentage + mute badge) and switches Windows default playback output to that Sonar channel on press. |
| **Mute Sonar Channel** | Shows live mute state and toggles mute for any Sonar channel (`Master`, `Gaming`, `Chat`, `Media`, `Aux`, `Mic`). |
| **Set Sonar Volume** | Set a channel to an exact volume (`0–100%`) or step up/down (`+/- %`) on press. |
| **Switch Sonar Output** | Change the physical playback device for a Sonar channel (or all outputs), with optional **toggle** between two devices. |
| **Switch Sonar Input** | Change the physical microphone input device for Sonar `Mic`, with optional **toggle** between two mics. |
| **Load Sonar Preset** | Load any saved SteelSeries Sonar EQ preset/configuration with one press. |

---

## Features

- **Animated GIF support**: Upload **PNG, JPG, SVG, or animated GIF** custom icons on any action. When a GIF is uploaded with no overlays active on top, it is passed through natively so StreamDock animates it at full quality.
- **Bilingual UI (English & Español)**: Auto-detects your StreamDock language or lets you switch manually between **English** and **Español** directly inside the Property Inspector.
- **Highly customizable**: Toggle and style the volume bar (position, thickness, active/background color), percentage (position, size, color), optional label, mute color, and active-output border color.
- **Single native Rust binary**: No Node.js or Python runtime required.
- **Smart shared polling**: Uses one lightweight HTTP polling loop on `127.0.0.1` **only when at least one live button (`Channel Volume` or `Mute`) is visible**, and only calls `setImage` when the rendered state actually changes.

---

## Why polling? (And why it uses almost zero resources)

**SteelSeries Sonar's local API does not expose WebSockets or push events** — it only provides local HTTP REST endpoints (`GET /volumeSettings/classic`, `PUT ...`). Because there is no event stream to subscribe to, polling is the only reliable way to reflect volume changes made outside the plugin (for example, with your keyboard's volume wheel or inside SteelSeries GG).

To keep resource usage negligible:
- All visible live buttons share **one single HTTP request** to `127.0.0.1` per interval (default `500 ms`, configurable from `150–5000 ms`).
- If you only place non-live buttons (like presets or device switchers), **polling pauses automatically**.
- The plugin caches the last rendered state and **only sends `setImage`** when volume %, mute state, default output, or settings actually change.
- Actions triggered from the plugin (`Mute`, `Set Volume`) refresh immediately instead of waiting for the next tick.

---

## Requirements

- **Windows 10 / 11**
- **SteelSeries GG** with **Sonar** enabled (**Classic mode**)
- **VSD Craft / StreamDock**
- **Rust** (`cargo` / `rustc`) to build from source

---

## Quick Install

1. Clone this repository:
   ```powershell
   git clone https://github.com/S-mazo/VSD-sonar.git
   cd VSD-sonar
   ```
2. Build and install:
   ```powershell
   .\build-and-install.ps1
   ```
   This compiles `sonar-volume-plugin.exe` in release mode and installs the plugin to:
   ```
   %AppData%\HotSpot\StreamDock\plugins\com.smazo.sonar-volume.sdPlugin
   ```
3. Fully close and restart **VSD Craft / StreamDock**.
4. Find **SteelSeries Sonar** in the action list and drag any of the 6 actions onto your deck.

---

## Architecture

| File | Responsibility |
| --- | --- |
| `src/main.rs` | CLI parsing (`-port`, `-pluginUUID`, `-registerEvent`), `--test-sonar` diagnostic mode, logging to `%TEMP%\sonar-volume-plugin.log`. |
| `src/sonar.rs` | Discovers Sonar's dynamic port from `coreProps.json` → `/subApps`; wraps volume, mute, device list, redirection switching, and preset APIs with auto-rediscovery. |
| `src/audio.rs` | Windows Core Audio integration (`IMMDeviceEnumerator` + `IPolicyConfig::SetDefaultEndpoint`). |
| `src/render.rs` | Generates 144×144 Base64 SVG cards and supports raw passthrough for animated GIFs. |
| `src/streamdock.rs` | StreamDock WebSocket client handling all 6 actions, catalog queries (`sendToPlugin` / `sendToPropertyInspector`), and smart polling. |

---

## Debugging

Test Sonar discovery, volume reading, default Windows output detection, and SVG rendering without opening StreamDock:

```powershell
.\target\release\sonar-volume-plugin.exe --test-sonar
Get-Content "$env:TEMP\sonar-volume-plugin.log"
```

---

## License

Open-source personal project. Feel free to use, modify, and adapt it for your setup.
