[🇹🇷 Türkçe](README.tr.md)

# Havit MS963WB Control Center for Linux

![Linux](https://img.shields.io/badge/Platform-Linux-informational?logo=linux&logoColor=white)
![C++20 / Qt6](https://img.shields.io/badge/C%2B%2B20-Qt6-41CD52?logo=qt&logoColor=white)
![AppImage](https://img.shields.io/badge/Package-AppImage-blue)
![License: AGPL-3.0-only](https://img.shields.io/badge/License-AGPL--3.0--only-orange)

A lightweight, native open-source Linux application for configuring the **Havit MS963WB** gaming mouse (`VID 0x248a`, `PID 0x5b49 / 0x5b4a`, Telink `TLSR8278` — 2.4 GHz wireless dongle and wired USB) without needing the Windows driver, a virtual machine, or Wine.

It does not sit idle in your system tray, ships as a single self-contained **AppImage**, and can be cleanly removed from your system in one click.

---

## Features

All features below have been verified on real hardware:

| Feature | Details |
|---|---|
| **DPI Stages** | 6 configurable stages (300–12000 DPI, 100 DPI steps), clickable active stage buttons with instant hardware switching, and live status sync every 3 seconds. |
| **Polling Rate** | 125 / 250 / 500 / 1000 Hz USB report rate selection. |
| **LED Effects** | 6 onboard lighting modes: Neon, Breathing, Flicker, Flow Water, Ambilight, and Off. |
| **Button Remapping & Key Hold** | Assign mouse functions, media keys, shortcuts, or any key combination (including `Meta` and `Menu`) to all 6 physical buttons. Includes an optional `havit-hold` `systemd --user` service (enabled by default, toggleable in the **Buttons** tab) for true press-and-hold on keyboard bindings. |
| **Wired Hardware Macros** | Record, edit, and store hardware macros up to 71 records per slot with loop modes over wired USB. |
| **Profiles** | 5 independent profiles, read current settings from device, and import/export `.ini` profile files. |
| **Languages** | Full English and Turkish UI, auto-detected from system locale and switchable under **Settings → Dil / Language**. |

---

## Installation

### AppImage (Recommended)

```bash
chmod +x Havit-MS963WB-x86_64.AppImage
./Havit-MS963WB-x86_64.AppImage
```

On first launch, the app offers to integrate itself into your application menu (after which the downloaded AppImage is no longer needed). Opening a newer AppImage offers an in-place update. **Settings → Remove from system...** removes the installed copy, desktop entry, and optional `havit-hold` user service.

### Build from Source

Dependencies: CMake (≥ 3.22), Ninja, C++20 compiler, Qt6 (`Core`, `Widgets`, `Test`), `hidapi`. An Arch Linux `packaging/PKGBUILD` is also included.

```bash
cmake -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build
ctest --test-dir build --output-on-failure
./build/havit-ms963wb
```

### Device Permissions (`udev`)

Install the included `udev` rule once so your user account can access the mouse without `root` privileges. Keep the `70-` prefix so it runs before systemd's `uaccess` rule:

```bash
sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb --subsystem-match=input
```

### Command-Line Tools

```bash
./build/ms963wb-cli --list   # List detected MS963WB HID interfaces
./build/ms963wb-cli --info   # Read current hardware settings (read-only)
python3 tools/poll-rate.py   # Measure live mouse polling rate
```

---

## Known Hardware Limitations

- **Hardware macros over 2.4 GHz wireless:** Hardware macros with long delays can behave inconsistently over the 2.4 GHz wireless receiver due to a firmware limitation; they work reliably over a wired USB connection.
- **Fixed DPI LED colors:** The LED color of each of the 6 DPI stages is fixed in hardware (Red, Green, Blue, Pink, Yellow, Turquoise).
- **No LOD support:** Lift-off Distance (LOD) adjustment is not supported by this hardware.
- **Press-and-hold for keyboard bindings:** The mouse firmware sends keyboard button bindings as a single tap rather than holding the key down. True press-and-hold is provided via the optional `havit-hold` `systemd --user` service (enabled by default; can be turned off in the **Buttons** tab to write direct single-tap bindings to the mouse).

---

## Project Layout

- `src/core/` — UI-independent HID protocol, profile model, and INI storage library (`Qt6::Core` + `hidapi`), unit-tested with `MockTransport`.
- `src/ui/` — Qt6 Widgets desktop application.
- `src/hold/` — Lightweight `havit-hold` (`evdev` → `uinput`) helper without Qt dependencies.
- `docs/PROTOCOL.md` — USB HID protocol specification.

---

## Disclaimer & License

1. **Unofficial community software:** Not affiliated with, endorsed by, or sponsored by Havit or Telink. Brand and product names are used solely to identify compatible hardware.
2. **No warranty (AGPL-3.0-only):** Provided **"AS-IS"** under the [GNU AGPL-3.0-only](LICENSE) license without any express or implied warranty; the user assumes all responsibility for its use.
3. **No firmware flashing:** This software does not flash or update firmware; it only sends standard USB HID configuration commands.
