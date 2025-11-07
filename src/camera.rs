use crate::math::{Vec2, lerp, clamp};

pub struct Camera {
    pub pos: Vec2,
    pub zoom: f32,
    pub vel: Vec2,
    warp_from: Vec2,
    warp_to: Vec2,
    warp_t: f32,
    pub warp_anim: bool,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            pos: Vec2::new(0.0,0.0),
            zoom: 1.0,
            vel: Vec2::new(0.0,0.0),
            warp_from: Vec2::new(0.0,0.0),
            warp_to: Vec2::new(0.0,0.0),
            warp_t: 1.0,
            warp_anim: false
        }
    }
    pub fn update(&mut self, dt:f32){
        self.pos = self.pos.add(self.vel.mul(dt));
        if self.warp_t < 1.0 {
            self.warp_t = (self.warp_t + dt).min(1.0);
            let x = lerp(self.warp_from.x, self.warp_to.x, ease(self.warp_t));
            let y = lerp(self.warp_from.y, self.warp_to.y, ease(self.warp_t));
            self.pos = Vec2::new(x,y);
        }
        self.zoom = clamp(self.zoom, 0.2, 5.0);
    }
    pub fn instant_warp(&mut self, dst:Vec2){ self.pos = dst; self.warp_t = 1.0; }
    pub fn animated_warp(&mut self, dst:Vec2){ self.warp_from = self.pos; self.warp_to = dst; self.warp_t = 0.0; }
    pub fn warp_done(&self) -> bool { self.warp_t >= 1.0 }
}

fn ease(t:f32)->f32{
    let t = t.min(1.0).max(0.0);
    t*t*(3.0-2.0*t)
}
