use std::fmt;

// MAC Address
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct MacAddress(pub [u8; 6]);

impl MacAddress {
    pub fn parse(test: &str) -> Option<MacAddress> {
        let hex: String = text.chars().filter(|c| *c != ':' && *c != '-').collect;
        if hex.len() != 12 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut bytes = [0u8; 6];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()?;
        }
        Some(MacAddress(bytes))
    }

    pub fn is_locally_administered(&self) -> bool {
        self.0[0] & 0x02 != 0
    }
}
