mod wifi;

use std::process::Command;

// One access point heard in a scan
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Sighting {
    pub address: String,            // "34:12:98:AA:BB:CC"
    pub name: Option<String>,       // the SSID; None for hidden networks
    pub signal_dbm: Option<f32>,    // -52.0 (closer to 0 = stronger)
    pub frequency_mhz: Option<u32>, // 5180
}

// Run iw and return what it heard
pub fn scan_wifi(interface: &str) -> Result<Vec<Sighting>, String> {
    let output = Command::new("iw")
        .args(["dev", interface, "scan", "dump"])
        .output()
        .map_err(|error| format!("could not run iw: {error}"))?;

    if !output.status.success() {
        // iw explains what went wrong on stderr
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(parse_iw_scan(&text))
}

// Turn the text into sightings
pub fn parse_iw_scan(text: &str) -> Vec<Sighting> {
    let mut sightings = Vec::new();
    let mut current: Option<Sighting> = None; // the access point being read

    for line in text.lines() {
        // "BSS 34:12:98:aa:bb:cc(on wlan0)" starts a new access point
        if let Some(rest) = line.strip_prefix("BSS ") {
            if let Some(finished) = current.take() {
                sightings.push(finished);
            }
            let address: String = rest.chars().take(17).collect();
            current = Some(Sighting {
                address: address.to_uppercase(),
                ..Default::default()
            });
            continue;
        }

        // Detail lines belong to the current access point
        let Some(sighting) = current.as_mut() else {
            continue;
        };
        let line = line.trim();

        if let Some(value) = line.strip_prefix("SSID: ") {
            sighting.name = Some(value.to_string());
        } else if let Some(value) = line.strip_prefix("signal: ") {
            // "-52.00 dBm" -> take the first word, turn it into a number
            sighting.signal_dbm = value.split_whitespace().next().and_then(|n| n.parse().ok());
        } else if let Some(value) = line.strip_prefix("freq: ") {
            sighting.frequency_mhz = value.parse::<f32>().ok().map(|f| f as u32);
        }
    }

    // Save last access point here
    if let Some(finished) = current {
        sightings.push(finished);
    }
    sightings
}

fn main() {
    match scan_wifi("wlan0") {
        Ok(sightings) => {
            for s in sightings {
                println!(
                    "{}  {:>7?} dBm  {}",
                    s.address,
                    s.signal_dbm,
                    s.name.as_deref().unwrap_or("(hidden)")
                );
            }
        }
        Err(problem) => eprintln!("Wi-Fi scan failed: {problem}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_two_access_points() {
        let sample = "\
BSS 34:12:98:aa:bb:cc(on wlan0) -- associated
\tfreq: 5180.0
\tsignal: -52.00 dBm
\tSSID: Home Net
BSS 60:60:1f:12:34:56(on wlan0)
\tfreq: 2437
\tsignal: -71.00 dBm
\tSSID: DJI-MINI4PRO-4A1C
";
        let sightings = parse_iw_scan(sample);
        assert_eq!(sightings.len(), 2);
        assert_eq!(sightings[0].address, "34:12:98:AA:BB:CC");
        assert_eq!(sightings[0].name.as_deref(), Some("Home Net"));
        assert_eq!(sightings[0].signal_dbm, Some(-52.0));
        assert_eq!(sightings[1].frequency_mhz, Some(2437));
    }
}
