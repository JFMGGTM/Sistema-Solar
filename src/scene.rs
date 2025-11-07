use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use crate::math::Vec2;

pub struct Body {
    pub name: &'static str,
    pub color: u32,
    pub radius: f32,       // en px del mundo
    pub orbit_r: f32,      // en px del mundo
    pub orbit_w: f32,      // rad/s
    pub spin_w: f32,       // rad/s
    pub theta: f32,
    pub spin: f32,
}

pub struct Star { pub x:i32, pub y:i32, pub c:u32 }

pub struct System {
    pub bodies: Vec<Body>,
    pub stars: Vec<Star>,
    pub show_orbits: bool,
}

impl System {
    pub fn demo() -> Self {
        let mut bodies = vec![
            Body { name:"Sol", color:0xFFD34A, radius: 26.0, orbit_r:0.0, orbit_w:0.0, spin_w:0.1, theta:0.0, spin:0.0 },
            Body { name:"Mercurio", color:0xC0B283, radius: 6.0,  orbit_r: 70.0,  orbit_w: 1.6, spin_w: 2.0, theta:0.0, spin:0.0 },
            Body { name:"Venus",    color:0xD2A679, radius: 8.0,  orbit_r: 110.0, orbit_w: 1.2, spin_w: 1.2, theta:0.5, spin:0.0 },
            Body { name:"Tierra",   color:0x4AA3FF, radius: 9.0,  orbit_r: 150.0, orbit_w: 1.0, spin_w: 3.0, theta:1.0, spin:0.0 },
            Body { name:"Marte",    color:0xE16B5A, radius: 7.0,  orbit_r: 190.0, orbit_w: 0.8, spin_w: 2.8, theta:1.7, spin:0.0 },
            Body { name:"Júpiter",  color:0xD8C39F, radius: 16.0, orbit_r: 260.0, orbit_w: 0.5, spin_w: 4.0, theta:2.4, spin:0.0 },
        ];
        let stars = gen_stars(600, 400, 900, 42);
        Self { bodies, stars, show_orbits: true }
    }

    pub fn update(&mut self, dt:f32) {
        for b in &mut self.bodies {
            b.theta += b.orbit_w * dt * 0.25;
            b.spin  += b.spin_w  * dt;
        }
    }

    pub fn body_pos(&self, idx:usize) -> Vec2 {
        let b = &self.bodies[idx];
        if b.orbit_r == 0.0 { return Vec2::new(0.0,0.0); }
        Vec2::new(b.orbit_r * b.theta.cos(), b.orbit_r * b.theta.sin())
    }
}

fn gen_stars(w:usize, h:usize, n:usize, seed:u64) -> Vec<Star> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        let x = rng.gen_range(0..w as i32);
        let y = rng.gen_range(0..h as i32);
        let tone:u8 = rng.gen_range(180..255);
        let col = ((tone as u32) << 16) | ((tone as u32) << 8) | (tone as u32);
        v.push(Star { x, y, c: col });
    }
    v
}
