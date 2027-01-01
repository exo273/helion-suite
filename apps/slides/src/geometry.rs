use super::*;
use std::f64::consts::TAU;
pub const HANDLES: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    Size(i8, i8),
    Rotate,
}

pub fn turn(x: f64, y: f64, angle: f64) -> (f64, f64) {
    let (s, c) = angle.to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}
impl Obj {
    // Axis-aligned bounds for guides and distribution only. Handles use local coordinates.
    pub fn bounds(&self) -> [f64; 4] {
        let (s, c) = self.angle.to_radians().sin_cos();
        let (x, y) = self.center();
        let w = (self.w * c.abs() + self.h * s.abs()) / 2.;
        let h = (self.h * c.abs() + self.w * s.abs()) / 2.;
        [x - w, y - h, x + w, y + h]
    }
    pub fn handle(&self, x: f64, y: f64, z: f64) -> Option<Handle> {
        if self.hidden || self.locked || self.connector.is_some() {
            return None;
        }
        let (a, b) = self.center();
        let (x, y) = turn(x - a, y - b, -self.angle);
        if x.hypot(y + self.h / 2. + 24. / z) * z < 9. {
            return Some(Handle::Rotate);
        }
        HANDLES
            .iter()
            .map(|&(i, j)| {
                let distance = (x - i as f64 * self.w / 2.).hypot(y - j as f64 * self.h / 2.) * z;
                (distance, Handle::Size(i, j))
            })
            .filter(|p| p.0 < 8.)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|p| p.1)
    }
    pub fn outline(&self, c: &cairo::Context, z: f64, single: bool) {
        self.draw_handles(c, z, single, true)
    }
    pub fn draw_handles(&self, c: &cairo::Context, z: f64, single: bool, rotation: bool) {
        if self.hidden || self.connector.is_some() {
            return;
        }
        c.save().unwrap();
        let (x, y) = self.center();
        c.translate(x, y);
        c.rotate(self.angle.to_radians());
        c.set_line_width(1.6 / z);
        let ink = if self.locked { "#909090" } else { "#347fed" };
        render::color(c, ink);
        c.rectangle(-self.w / 2., -self.h / 2., self.w, self.h);
        c.stroke().unwrap();
        if single && !self.locked {
            let top = -self.h / 2.;
            if rotation {
                c.move_to(0., top);
                c.line_to(0., top - 24. / z);
                c.stroke().unwrap();
            }
            for (i, j) in HANDLES {
                let x = i as f64 * self.w / 2.;
                let y = j as f64 * self.h / 2.;
                c.rectangle(x - 4. / z, y - 4. / z, 8. / z, 8. / z);
                render::color(c, "#ffffff");
                c.fill_preserve().unwrap();
                render::color(c, ink);
                c.stroke().unwrap()
            }
            if rotation {
                c.arc(0., top - 24. / z, 5.5 / z, 0., TAU);
                render::color(c, "#ffffff");
                c.fill_preserve().unwrap();
                render::color(c, ink);
                c.stroke().unwrap();
            }
        }
        c.restore().unwrap()
    }
    pub fn drag_handle(
        &mut self,
        orig: &Obj,
        handle: Handle,
        start: (f64, f64),
        delta: (f64, f64),
        shift: bool,
    ) {
        let (cx, cy) = orig.center();
        let (dx, dy) = delta;
        match handle {
            Handle::Rotate => {
                let (x, y) = (start.0 - cx, start.1 - cy);
                let a = orig.angle + ((y + dy).atan2(x + dx) - y.atan2(x)).to_degrees();
                self.angle = (if shift { (a / 15.).round() * 15. } else { a }).rem_euclid(360.);
            }
            Handle::Size(i, j) => {
                let (dx, dy) = turn(dx, dy, -orig.angle);
                let (a, b) = (i as f64, j as f64);
                let (w, h) = (orig.w, orig.h);
                if (orig.kind == "image") != shift {
                    let factor =
                        1. + (dx * a * w + dy * b * h) / ((a * w).powi(2) + (b * h).powi(2));
                    let k = factor.max(8. / w.min(h));
                    self.w = w * k;
                    self.h = h * k;
                } else {
                    self.w = if i == 0 { w } else { (w + a * dx).max(8.) };
                    self.h = if j == 0 { h } else { (h + b * dy).max(8.) };
                }
                let (sx, sy) = turn(a * (self.w - w) / 2., b * (self.h - h) / 2., orig.angle);
                self.x = cx + sx - self.w / 2.;
                self.y = cy + sy - self.h / 2.
            }
        }
    }
}
impl Slide {
    pub fn visible(&self, o: &Obj) -> bool {
        !o.hidden
            && o.connector.is_none_or(|(a, b)| {
                [a, b]
                    .iter()
                    .all(|&j| self.objects.get(j).is_some_and(|v| !v.hidden))
            })
    }
    pub fn group_ids(&self, j: usize) -> Vec<usize> {
        let g = self.objects[j].group;
        if g == 0 {
            return vec![j];
        }
        self.objects
            .iter()
            .enumerate()
            .filter(|(i, o)| *i == j || g != 0 && g == o.group)
            .map(|(i, _)| i)
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opposite_anchor_stays_fixed() {
        for kind in ["rect", "image"] {
            let mut orig = Obj::new(kind, 30., 70., 300., 120.);
            orig.angle = 37.;
            for (i, j) in HANDLES {
                let opposite = |o: &Obj| {
                    let (a, b) = turn(-o.w * i as f64 / 2., -o.h * j as f64 / 2., o.angle);
                    (o.center().0 + a, o.center().1 + b)
                };
                let mut t = orig.clone();
                t.drag_handle(&orig, Handle::Size(i, j), (0., 0.), (47., -13.), false);
                let (x, y) = opposite(&orig);
                let (a, b) = opposite(&t);
                assert!((x - a).hypot(y - b) < 1e-8);
                if kind == "image" {
                    assert!((t.w / t.h - 2.5).abs() < 1e-8)
                }
                let p = opposite(&t);
                assert_eq!(t.handle(p.0, p.1, 1.), Some(Handle::Size(-i, -j)));
            }
        }
    }
}
