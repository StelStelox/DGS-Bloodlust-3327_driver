//TODO: ADD ude RULES!!!

use std::{thread, time::Duration};

const VENDOR_ID: u16 = 0x04D9;
const PRODUCT_ID: u16 = 0xA09F;
const INTERFACE: u8 = 2;

const XOR_KEY: [u8; 6] = *b"FB1376";
const OFFSETS: [i8; 8] = [0x25, -0x0A, -0x1C, 0x76, 0x47, 0x54, -0x1A, 0x76];

pub struct BloodlustMouse {
    handle: rusb::DeviceHandle<rusb::GlobalContext>,
}

#[derive(Debug, Clone, Copy)]
pub enum WaveDirection {
    Forward = 0x00,
    Reverse = 0x02,
}

#[derive(Debug, Clone, Copy)]
pub enum LightingMode {
    Off,
    Static { r: u8, g: u8, b: u8, brightness: u8 },
    Wave { speed: u8, direction: WaveDirection },
    Neon,
}

impl BloodlustMouse {
    pub fn open() -> rusb::Result<Self> {
        let handle =
            rusb::open_device_with_vid_pid(VENDOR_ID, PRODUCT_ID).ok_or(rusb::Error::NoDevice)?;

        if rusb::supports_detach_kernel_driver() {
            handle.set_auto_detach_kernel_driver(true)?;
        }

        handle.claim_interface(INTERFACE)?;
        Ok(Self { handle })
    }

    pub fn set_mode(&self, mode: LightingMode) -> rusb::Result<()> {
        let mode_cmd = match mode {
            LightingMode::Off => [0x0D, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            LightingMode::Static {
                r,
                g,
                b,
                brightness,
            } => {
                self.send_command([0x0C, r, g, b, 0x00, 0x00, 0x00])?;
                thread::sleep(Duration::from_millis(25));

                [0x0D, 0x01, brightness, 0x04, 0x00, 0x00, 0x00]
            }
            LightingMode::Wave { speed, direction } => {
                let speed = speed.clamp(1, 4);
                [0x0D, 0x02, speed, direction as u8, 0x00, 0x00, 0x00]
            }
            // Replace
            LightingMode::Neon => [0x0D, 0x04, 0xFF, 0x02, 0x00, 0x00, 0x00],
        };

        self.send_command(mode_cmd)?;
        thread::sleep(Duration::from_millis(25));

        self.send_command([0x08, 0xAA, 0xCC, 0xEE, 0x00, 0x00, 0x00])?;
        Ok(())
    }

    pub fn send_command(&self, raw_7: [u8; 7]) -> rusb::Result<()> {
        let mut packet = [0u8; 8];
        packet[..7].copy_from_slice(&raw_7);

        // Checksum: (!sum(b0..b6)) & 0xFF
        let sum = raw_7.iter().fold(0u8, |acc, &x| acc.wrapping_add(x));
        packet[7] = !sum;

        let encrypted = encrypt_packet(packet);

        // bmRequestType = 0x21 (Out | Class | Interface)
        let req_type = rusb::request_type(
            rusb::Direction::Out,
            rusb::RequestType::Class,
            rusb::Recipient::Interface,
        );

        self.handle.write_control(
            req_type,
            0x09,             // bRequest: SET_REPORT
            0x0300,           // wValue: Feature Report 0x03, ID 0x00
            INTERFACE as u16, // wIndex: Interface 2
            &encrypted,
            Duration::from_secs(1),
        )?;

        Ok(())
    }
}

impl Drop for BloodlustMouse {
    fn drop(&mut self) {
        let _ = self.handle.release_interface(INTERFACE);
    }
}

fn encrypt_packet(mut p: [u8; 8]) -> [u8; 8] {
    // Byte Swapping: 0↔5, 1↔4, 2↔7, 3↔6
    p.swap(0, 5);
    p.swap(1, 4);
    p.swap(2, 7);
    p.swap(3, 6);

    // XOR 1..=6 keys "FB1376"
    for i in 0..6 {
        p[i + 1] ^= XOR_KEY[i];
    }

    let val = u64::from_be_bytes(p).rotate_left(3);
    p = val.to_be_bytes();

    for i in 0..8 {
        p[i] = p[i].wrapping_add_signed(OFFSETS[i]);
    }

    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checksum_and_encryption() {
        let raw_7 = [0x08, 0xAA, 0xCC, 0xEE, 0x00, 0x00, 0x00];
        let sum = raw_7.iter().fold(0u8, |acc, &x| acc.wrapping_add(x));
        let checksum = !sum;

        assert_eq!(checksum, 0x93);

        let mut packet = [0u8; 8];
        packet[..7].copy_from_slice(&raw_7);
        packet[7] = checksum;

        let encrypted = encrypt_packet(packet);
        assert_ne!(encrypted, packet);
        assert_ne!(encrypted, [0u8; 8]);
    }

    #[test]
    #[ignore]
    fn test_hardware_modes() {
        let mouse = BloodlustMouse::open().unwrap();

        mouse
            .set_mode(LightingMode::Static {
                r: 79,
                g: 255,
                b: 79,
                brightness: 0xFF,
            })
            .unwrap();
        thread::sleep(Duration::from_secs(10));

        mouse
            .set_mode(LightingMode::Wave {
                speed: 4,
                direction: WaveDirection::Forward,
            })
            .unwrap();
        thread::sleep(Duration::from_secs(10));

        mouse.set_mode(LightingMode::Off).unwrap();
    }
}
