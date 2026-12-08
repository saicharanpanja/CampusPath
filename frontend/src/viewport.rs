//! Rechnen mit dem Kartenausschnitt: einpassen, verschieben, zoomen.

use crate::types::Viewport;

/// Kleinste und größte erlaubte Zoomstufe.
pub const MIN_ZOOM: f64 = 0.02;
pub const MAX_ZOOM: f64 = 4.0;

impl Viewport {
    /// Passt eine Karte (`map_w` x `map_h`) mittig in den sichtbaren Bereich (`view_w` x `view_h`).
    pub fn fit(map_w: f64, map_h: f64, view_w: f64, view_h: f64) -> Viewport {
        if map_w <= 0.0 || map_h <= 0.0 || view_w <= 0.0 || view_h <= 0.0 {
            return Viewport::default();
        }
        let zoom = (view_w / map_w)
            .min(view_h / map_h)
            .clamp(MIN_ZOOM, MAX_ZOOM);
        Viewport {
            pan_x: (view_w - map_w * zoom) / 2.0,
            pan_y: (view_h - map_h * zoom) / 2.0,
            zoom,
        }
    }

    /// Verschiebt die Karte um `dx`/`dy` Bildschirm-Pixel (beim Ziehen mit der Maus).
    pub fn pan_by(&mut self, dx: f64, dy: f64) {
        self.pan_x += dx;
        self.pan_y += dy;
    }

    /// Zoomt um `factor` (z. B. 1.15 = rein, 1/1.15 = raus).
    /// Der Punkt unter der Maus (`cx`/`cy`) bleibt dabei an derselben Stelle.
    pub fn zoom_at(&mut self, factor: f64, cx: f64, cy: f64) {
        let new_zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        // Welcher Kartenpunkt liegt gerade unter der Maus?
        let map_x = (cx - self.pan_x) / self.zoom;
        let map_y = (cy - self.pan_y) / self.zoom;
        // Verschiebung so anpassen, dass dieser Punkt unter der Maus bleibt.
        self.pan_x = cx - map_x * new_zoom;
        self.pan_y = cy - map_y * new_zoom;
        self.zoom = new_zoom;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karte_wird_eingepasst() {
        // Karte 2000 x 1000 in einem Bereich 1000 x 1000: halbe Größe, oben und unten Rand.
        let v = Viewport::fit(2000.0, 1000.0, 1000.0, 1000.0);
        assert_eq!(v.zoom, 0.5);
        assert_eq!(v.pan_x, 0.0);
        assert_eq!(v.pan_y, 250.0);
    }

    #[test]
    fn verschieben_addiert() {
        let mut v = Viewport::default();
        v.pan_by(10.0, -5.0);
        assert_eq!((v.pan_x, v.pan_y), (10.0, -5.0));
    }

    #[test]
    fn punkt_unter_der_maus_bleibt_stehen() {
        let mut v = Viewport {
            pan_x: 100.0,
            pan_y: 50.0,
            zoom: 0.5,
        };
        let (cx, cy) = (300.0, 200.0);
        let vorher = ((cx - v.pan_x) / v.zoom, (cy - v.pan_y) / v.zoom);
        v.zoom_at(2.0, cx, cy);
        let nachher = ((cx - v.pan_x) / v.zoom, (cy - v.pan_y) / v.zoom);
        assert_eq!(v.zoom, 1.0);
        assert_eq!(vorher, nachher);
    }

    #[test]
    fn zoom_hat_grenzen() {
        let mut v = Viewport::default();
        v.zoom_at(1000.0, 0.0, 0.0);
        assert_eq!(v.zoom, MAX_ZOOM);
        v.zoom_at(0.000_001, 0.0, 0.0);
        assert_eq!(v.zoom, MIN_ZOOM);
    }
}
