//! The accent colour the desktop is set to.
//!
//! Only KDE Plasma's is read, from `kdeglobals`. Elsewhere there is none.

/// Red, green and blue of the accent, `None` where the desktop names none.
pub fn accent() -> Option<[u8; 3]> {
    #[cfg(target_os = "linux")]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|dir| !dir.is_empty())
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| std::path::Path::new(&home).join(".config"))
            })?;
        parse_kdeglobals(&std::fs::read_to_string(config.join("kdeglobals")).ok()?)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// An accent the user picked wins over the colour scheme's selection colour.
#[cfg(any(target_os = "linux", test))]
fn parse_kdeglobals(text: &str) -> Option<[u8; 3]> {
    let value = |section: &str, key: &str| {
        let mut inside = false;
        text.lines().map(str::trim).find_map(|line| {
            if line.starts_with('[') {
                inside = line == section;
                return None;
            }
            let (name, value) = line.split_once('=')?;
            (inside && name.trim() == key).then(|| value.trim())
        })
    };
    let rgb = |value: &str| {
        let mut parts = value.split(',').map(|part| part.trim().parse().ok());
        Some([parts.next()??, parts.next()??, parts.next()??])
    };
    value("[General]", "AccentColor")
        .and_then(rgb)
        .or_else(|| value("[Colors:Selection]", "BackgroundNormal").and_then(rgb))
}

#[cfg(test)]
mod tests {
    use super::parse_kdeglobals;

    #[test]
    fn the_chosen_accent_wins_over_the_scheme() {
        let text = "[Colors:Selection]\nBackgroundNormal=61,174,233\n\n[General]\nName=x\nAccentColor=146,110,228\n";
        assert_eq!(parse_kdeglobals(text), Some([146, 110, 228]));
        let text = "[Colors:Selection]\nBackgroundNormal=61,174,233\n[General]\nName=x\n";
        assert_eq!(parse_kdeglobals(text), Some([61, 174, 233]));
    }

    #[test]
    fn a_missing_or_broken_value_is_no_accent() {
        assert_eq!(parse_kdeglobals("[General]\nAccentColor=red\n"), None);
        assert_eq!(parse_kdeglobals("[General]\nAccentColor=1,2\n"), None);
        assert_eq!(parse_kdeglobals("AccentColor=1,2,3\n"), None);
    }
}
