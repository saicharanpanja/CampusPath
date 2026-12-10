//! Hilfsfunktionen für die Stockwerke eines Gebäudes.

use crate::types::FloorInfo;

/// Das Stockwerk, das beim Öffnen eines Gebäudes gezeigt wird:
/// das Erdgeschoss (0), sonst das erste in der Liste.
pub fn default_floor(floors: &[FloorInfo]) -> Option<i8> {
    floors
        .iter()
        .find(|f| f.floor == 0)
        .or(floors.first())
        .map(|f| f.floor)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ein Test-Stockwerk mit Nummer und Name, der Rest ist egal.
    fn floor(floor: i8, label: &str) -> FloorInfo {
        FloorInfo {
            floor,
            label: label.to_string(),
            map: String::new(),
            width: 100,
            height: 100,
        }
    }

    #[test]
    fn startet_im_erdgeschoss() {
        let floors = vec![floor(-2, "UG1"), floor(0, "EG"), floor(2, "OG1")];
        assert_eq!(default_floor(&floors), Some(0));
    }

    #[test]
    fn ohne_erdgeschoss_das_erste() {
        let floors = vec![floor(-2, "UG1"), floor(2, "OG1")];
        assert_eq!(default_floor(&floors), Some(-2));
        assert_eq!(default_floor(&[]), None);
    }
}
