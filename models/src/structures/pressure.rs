/// Pressure Stall Information.
#[derive(Debug)]
#[cfg_attr(feature = "test-helpers", derive(PartialEq))]
pub struct PressureInfo {
    pub some: PressureLine,
    pub full: PressureLine,
}

impl PressureInfo {
    /// Initializes [PressureInfo] from the contents of a pressure file.
    ///
    /// See <https://www.kernel.org/doc/html/latest/accounting/psi.html#pressure-interface>
    /// for the expected format.
    /// Returns [Option::None] if the format is bad.
    pub fn from_str(contents: &str) -> Option<Self> {
        let mut some = None;
        let mut full = None;

        for line in contents.lines() {
            let mut parts = line.split_whitespace();

            let Some(kind) = parts.next() else {
                continue;
            };

            let mut pressure_line = PressureLine::default();

            for field in parts {
                let Some((key, value)) = field.split_once('=') else {
                    continue;
                };

                match key {
                    "avg10" => pressure_line.avg10 = value.parse().ok()?,
                    "avg60" => pressure_line.avg60 = value.parse().ok()?,
                    "avg300" => pressure_line.avg300 = value.parse().ok()?,
                    "total" => pressure_line.total = value.parse().ok()?,
                    _ => {
                        return None;
                    }
                }
            }

            match kind {
                "some" => some = Some(pressure_line),
                "full" => full = Some(pressure_line),
                _ => {
                    return None;
                }
            }
        }

        Some(PressureInfo {
            some: some?,
            full: full?,
        })
    }
}

/// Pressure line for PSI interface.
///
/// Interface defines 2 lines: some and full.
/// See official docs.
#[derive(Debug)]
#[cfg_attr(feature = "test-helpers", derive(PartialEq))]
pub struct PressureLine {
    pub avg10: f64,
    pub avg60: f64,
    pub avg300: f64,
    pub total: u64,
}

impl Default for PressureLine {
    fn default() -> Self {
        PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_contents() {
        let psi = PressureInfo::from_str("");

        assert_eq!(psi, None);
    }

    #[test]
    fn test_parse_just_some() {
        let contents = "some avg10=0.87 avg60=0.41 avg300=0.11 total=18355798";
        let psi = PressureInfo::from_str(contents);

        assert_eq!(psi, None);
    }

    #[test]
    fn test_parse_just_full() {
        let contents = "full avg10=0.87 avg60=0.41 avg300=0.11 total=15870828";
        let psi = PressureInfo::from_str(contents);

        assert_eq!(psi, None);
    }

    #[test]
    fn test_parse_complete() {
        let contents = "
some avg10=0.67 avg60=0.43 avg300=0.21 total=22836037
full avg10=0.73 avg60=0.39 avg300=0.11 total=19950445
";
        let psi = PressureInfo::from_str(contents).unwrap();
        assert_eq!(
            psi.some,
            PressureLine {
                avg10: 0.67,
                avg60: 0.43,
                avg300: 0.21,
                total: 22836037,
            }
        );
        assert_eq!(
            psi.full,
            PressureLine {
                avg10: 0.73,
                avg60: 0.39,
                avg300: 0.11,
                total: 19950445,
            }
        );
    }

    #[test]
    fn test_parse_incomplete() {
        let contents = "
some avg10=0.67 avg300=0.21 total=22836037
full avg10=0.73 avg60=0.39 total=19950445
other avg60=20.1
";
        let psi = PressureInfo::from_str(contents);
        assert_eq!(psi, None);
    }
}
