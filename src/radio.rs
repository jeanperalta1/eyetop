// One observation of a radio produced by a scanner
#[derive(Clone, Debug)]
pub struct Sighting {
    pub kind: RadioKind,
    pub address: MacAddress,
    pub heard_at: Timestamp,
    pub rssi_dbm: Option<i16>,
    pub name: Option<String>,
    pub wifi: Option<WifiDetails>,
    pub bluetooth: Option<BluetoothDetails>,
}
