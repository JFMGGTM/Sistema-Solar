#[inline]
pub fn clamp(v: f32, a: f32, b: f32) -> f32 { v.max(a).min(b) }

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

#[derive(Clone, Copy, Debug)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn add(self, o: Vec2) -> Self { Self::new(self.x + o.x, self.y + o.y) }
    pub fn sub(self, o: Vec2) -> Self { Self::new(self.x - o.x, self.y - o.y) }
    pub fn mul(self, k: f32) -> Self { Self::new(self.x * k, self.y * k) }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y).sqrt() }
    pub fn norm(self) -> Self { let l = self.len().max(1e-6); Self::new(self.x/l, self.y/l) }
}
