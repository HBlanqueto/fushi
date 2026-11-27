/// A byte count as Finder writes it: decimal units, KB whole, MB with one decimal, GB and up with two.
pub fn byte_count(bytes: u64) -> String {
    const UNITS: [(&str, u64, usize); 4] = [
        ("TB", 1_000_000_000_000, 2),
        ("GB", 1_000_000_000, 2),
        ("MB", 1_000_000, 1),
        ("KB", 1_000, 0),
    ];
    match UNITS.iter().find(|(_, size, _)| bytes >= *size) {
        Some((unit, size, decimals)) => {
            format!("{:.*} {unit}", *decimals, bytes as f64 / *size as f64)
        }
        None => format!("{bytes} bytes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_count_uses_decimal_units_and_finder_precision() {
        assert_eq!(byte_count(512), "512 bytes");
        assert_eq!(byte_count(12_400), "12 KB");
        assert_eq!(byte_count(1_540_000), "1.5 MB");
        assert_eq!(byte_count(60_440_000_000), "60.44 GB");
    }
}
