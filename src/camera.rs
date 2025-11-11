use crate::math::{Vec3, Mat4, clamp};

pub struct Camera {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    pub vel: Vec3,
    warp_from: Vec3,
    warp_to: Vec3,
    warp_t: f32,
    pub warp_anim: bool,
    pub plane_only: bool,
}

impl Camera {
    pub fn new() -> Self {
        // Arranque con vista clara del sistema (mirando al origen)
        Self{
            pos: Vec3::new(0.0, 180.0, 450.0),
            yaw: -std::f32::consts::FRAC_PI_2,  // mirando hacia -Z
            pitch: -0.38,                        // leve inclinación hacia abajo
            fov: 60.0_f32.to_radians(),
            vel: Vec3::new(0.0,0.0,0.0),
            warp_from: Vec3::new(0.0,0.0,0.0),
            warp_to: Vec3::new(0.0,0.0,0.0),
            warp_t: 1.0, warp_anim:false,
            plane_only: false
        }
    }
    pub fn view(&self)->Mat4{
        let (sy,cy)=(self.yaw.sin(), self.yaw.cos());
        let (sp,cp)=(self.pitch.sin(), self.pitch.cos());
        let f = Vec3::new(cy*cp, sp, sy*cp);
        Mat4::look_at(self.pos, self.pos.add(f), Vec3::new(0.0,1.0,0.0))
    }
    pub fn update(&mut self, dt:f32){
        if self.warp_t < 1.0 {
            self.warp_t = (self.warp_t + dt).min(1.0);
            let t = ease(self.warp_t);
            self.pos = self.warp_from.mul(1.0 - t).add(self.warp_to.mul(t));
        } else {
            let mut v = self.vel;
            if self.plane_only { v.y = 0.0; }
            self.pos = self.pos.add(v.mul(dt));
        }
        self.fov = clamp(self.fov, 20.0_f32.to_radians(), 90.0_f32.to_radians());
        self.pitch = clamp(self.pitch, -1.45, 1.45);
    }
    pub fn forward(&self)->Vec3{
        let (sy,cy)=(self.yaw.sin(), self.yaw.cos());
        let (sp,cp)=(self.pitch.sin(), self.pitch.cos());
        Vec3::new(cy*cp, sp, sy*cp)
    }
    pub fn right(&self)->Vec3{
        let (sy,cy)=(self.yaw.sin(), self.yaw.cos());
        Vec3::new(cy, 0.0, sy).norm()
    }
    pub fn up(&self)->Vec3{ self.right().cross(self.forward()).norm() }
    pub fn instant_warp(&mut self, dst:Vec3){ self.pos = dst; self.warp_t = 1.0; }
    pub fn animated_warp(&mut self, dst:Vec3){ self.warp_from = self.pos; self.warp_to = dst; self.warp_t = 0.0; }
    pub fn warp_done(&self)->bool{ self.warp_t >= 1.0 }
}
#[inline] fn ease(t:f32)->f32{ let t=t.clamp(0.0,1.0); t*t*(3.0-2.0*t) }
