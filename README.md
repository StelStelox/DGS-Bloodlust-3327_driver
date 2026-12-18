# DEXP Bloodlust RGB Control Protocol (`04d9:a09f`)

Reverse-engineered USB HID protocol for controlling RGB lighting on the **DEXP Bloodlust** gaming mouse (Holtek controller, PixArt PMW3327 sensor).

## 1. USB Transport & Packet Format
* **Vendor ID / Product ID:** `0x04D9` / `0xA09F`
* **Control Interface:** USB Interface `2` (`wIndex = 2`)
* **Request Type:** USB Control Transfer (`HID SET_REPORT`)
  * `bmRequestType`: `0x21` (Host-to-Device | Class | Interface)
  * `bRequest`: `0x09` (`SET_REPORT`)
  * `wValue`: `0x0300` (Report Type: Feature `0x03`, Report ID: `0x00`)
* **Payload Length:** **8 bytes** (`[b0, b1, b2, b3, b4, b5, b6, checksum]`)
* **Checksum (`b7`):** `(!sum(b0..b6)) & 0xFF` (`255 - (sum of bytes 0..6 mod 256)`)
* **Inter-packet Delay:** ~20–25 ms

---

## 2. Packet Encryption (`FUN_00416110`)
Before sending over USB, every 8-byte payload (including the checksum) is obfuscated using the 6-byte ASCII key **`"FB1376"`** (`[0x46, 0x42, 0x31, 0x33, 0x37, 0x36]`):

1. **Byte Swapping:** Swap pairs `0 ↔ 5`, `1 ↔ 4`, `2 ↔ 7`, `3 ↔ 6`.
2. **XOR:** XOR bytes `1..6` with `"FB1376"`.
3. **Bitwise Rotate Left:** Circular left shift across all 64 bits by **3 bits**.
4. **Byte-wise Offsets:** Add/subtract constants per byte: `[+0x25, -0x0A, -0x1C, +0x76, +0x47, +0x54, -0x1A, +0x76]`.

---

## 3. Command Structure (Unencrypted Bytes)

| **Action** | **Byte 0** | **Byte 1** | **Byte 2** | **Byte 3** | **Bytes 4..6** | **Byte 7** |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Set RGB Color** | `0x0C` | `R` (`0..255`) | `G` (`0..255`) | `B` (`0..255`) | `0x00` | `Checksum` |
| **Set LED Mode** | `0x0D` | `Mode` (`0..11`) | `Param1` (Brightness / Speed) | `Param2` (Speed / Direction) | `0x00` | `Checksum` |
| **Commit to Flash** | `0x08` | `0xAA` | `0xCC` | `0xEE` | `0x00` | `Checksum` |

---

## 4. Lighting Modes (`Mode` in `0x0D`)
* **`0` - Off:** `[0x0D, 0x00, 0x00, 0x00]`
* **`1` - Steady (Static Color):** `[0x0D, 0x01, brightness, 0x04]`
  * `brightness`: `0..255` (`0xFF` = 100% brightness). Uses RGB values from `0x0C`.
* **`2` - Wave:** `[0x0D, 0x02, speed, direction]`
  * `speed`: `1..4` (`1` = fastest, `4` = slowest).
  * `direction`: `0x00` (forward) or `0x02` (reverse).
* **`3` - Breathing:** Smooth fade-in / fade-out of the selected RGB color.
* **`4` - Neon / Spectrum Cycle (Factory Default):** `[0x0D, 0x04, 0xFF, 0x02]` — cycles smoothly through the full RGB spectrum.
* **`5..11` - Additional Effects:** Reactive click, marquee, flicker, dual-color, etc.

---
