use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use crate::math::{Vec3, Mat4};
use crate::renderer::{Frame, Vtx};
use crate::obj::Mesh;

pub struct Body {
    pub name:&'static str,
    pub color:u32,
    pub radius:f32,
    pub orbit_r:f32,
    pub orbit_w:f32,
    pub spin_w:f32,
    pub tilt:f32,
    pub incl:f32,
    pub theta:f32,
    pub spin:f32,
    pub mesh: Mesh,
    pub model: Mat4,
}

pub struct System{
    pub bodies: Vec<Body>,
    pub stars: Vec<Vec3>,
    pub show_orbits: bool,
}

fn uv_sphere(stacks:usize, slices:usize)->Mesh{
    let mut pos=Vec::new();
    let mut idx=Vec::new();
    for i in 0..=stacks{
        let v=i as f32 / stacks as f32;
        let phi = v*std::f32::consts::PI;
        for j in 0..=slices{
            let u=j as f32 / slices as f32;
            let th = u*std::f32::consts::TAU;
            let x=th.cos()*phi.sin(); let y=phi.cos(); let z=th.sin()*phi.sin();
            pos.push(Vec3::new(x,y,z));
        }
    }
    for i in 0..stacks{
        for j in 0..slices{
            let a=i*(slices+1)+j;
            let b=a+slices+1;
            idx.push([a,b,a+1]);
            idx.push([a+1,b,b+1]);
        }
    }
    Mesh{pos, nrm:Vec::new(), idx}
}

fn starfield(n:usize, seed:u64)->Vec<Vec3>{
    let mut rng=StdRng::seed_from_u64(seed);
    let mut v=Vec::with_capacity(n);
    for _ in 0..n{
        let z:f32 = rng.gen_range(-1.0_f32..1.0_f32);
        let t:f32 = rng.gen_range(0.0_f32..std::f32::consts::TAU);
        let r = (1.0_f32 - z*z).sqrt();
        v.push(Vec3::new(r*t.cos(), z, r*t.sin()));
    }
    v
}

impl System{
    pub fn demo(w:usize,h:usize)->Self{
        let base = uv_sphere(16,24);
        let make = |name,color,radius,orbit_r,orbit_w,spin_w,tilt,incl,theta| -> Body {
            Body{
                name, color, radius, orbit_r, orbit_w, spin_w, tilt, incl, theta, spin:0.0,
                mesh: base.clone(),
                model: Mat4::identity()
            }
        };
        let bodies = vec![
            make("Sol", 0xFFD34A, 26.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0),
            make("Mercurio", 0xC0B283, 6.0, 70.0, 1.6, 2.0, 0.01, 0.0, 0.0),
            make("Venus", 0xD2A679, 8.0, 110.0, 1.2, 1.2, 0.01, 0.5_f32.to_radians(), 0.5),
            make("Tierra", 0x4AA3FF, 9.0, 150.0, 1.0, 3.0, 23.4_f32.to_radians(), 0.3, 1.0),
            make("Marte", 0xE16B5A, 7.0, 190.0, 0.8, 2.8, 25.0_f32.to_radians(), 0.4, 1.7),
            make("Júpiter", 0xD8C39F, 16.0, 260.0, 0.5, 4.0, 3.1_f32.to_radians(), 0.1, 2.4),
        ];
        // Mucho menos estrellas que antes (mejora rendimiento)
        let stars = starfield((w*h)/48, 7);
        Self{ bodies, stars, show_orbits: true }
    }

    pub fn update(&mut self, dt:f32){
        for b in &mut self.bodies{
            b.theta += b.orbit_w * dt * 0.25;
            b.spin  += b.spin_w  * dt;
        }
    }

    pub fn body_pos(&self, i:usize)->Vec3{
        let b=&self.bodies[i];
        if b.orbit_r==0.0 { return Vec3::new(0.0,0.0,0.0); }
        let p = Vec3::new(b.orbit_r * b.theta.cos(), 0.0, b.orbit_r * b.theta.sin());
        Mat4::rotation_x(b.incl) * p
    }

    pub fn draw(&mut self, fb:&mut Frame, proj:&Mat4, view:&Mat4, light_dir:Vec3){
        // estrellas (skybox simple)
        for d in &self.stars{
            let dv = *view * (*d * 1000.0);
            let sp = *proj * dv;
            if !(sp.x.is_finite() && sp.y.is_finite()) { continue; }
            let x=(sp.x*0.5+0.5)*fb.w as f32;
            let y=(-sp.y*0.5+0.5)*fb.h as f32;
            fb.put(x as i32,y as i32, 0x707080);
        }

        // órbitas (pasos adaptativos por radio)
        if self.show_orbits {
            for (i,b) in self.bodies.iter().enumerate(){
                if i==0 || b.orbit_r<=1.0{continue;}
                let steps = (b.orbit_r/12.0).clamp(32.0, 128.0) as i32;
                let mut prev: Option<(f32,f32)> = None;
                for k in 0..=steps{
                    let t = (k as f32/steps as f32)*std::f32::consts::TAU;
                    let mut p = Vec3::new(b.orbit_r*t.cos(), 0.0, b.orbit_r*t.sin());
                    p = Mat4::rotation_x(b.incl) * p;
                    let sp = *proj * (*view * p);
                    if !(sp.x.is_finite() && sp.y.is_finite()){
                        prev=None;
                        continue;
                    }
                    let sx=(sp.x*0.5+0.5)*fb.w as f32;
                    let sy=(-sp.y*0.5+0.5)*fb.h as f32;
                    if let Some((px,py)) = prev { fb.line((px as i32,py as i32),(sx as i32,sy as i32),0x202038); }
                    prev=Some((sx,sy));
                }
            }
        }

        // cuerpos
        for (i,b) in self.bodies.iter_mut().enumerate(){
            let center = if i==0 {
                Vec3::new(0.0,0.0,0.0)
            } else {
                let p = Vec3::new(b.orbit_r * b.theta.cos(), 0.0, b.orbit_r * b.theta.sin());
                Mat4::rotation_x(b.incl) * p
            };
            let model = Mat4::translation(center)
                       * Mat4::rotation_y(b.spin)
                       * Mat4::rotation_x(b.tilt)
                       * Mat4::scale(Vec3::new(b.radius,b.radius,b.radius));
            let mvp = *proj * *view * model;
            let n2w = model;
            let col=b.color;
            for f in &b.mesh.idx{
                let v0 = Vtx{ p:b.mesh.pos[f[0]], n:b.mesh.pos[f[0]], col };
                let v1 = Vtx{ p:b.mesh.pos[f[1]], n:b.mesh.pos[f[1]], col };
                let v2 = Vtx{ p:b.mesh.pos[f[2]], n:b.mesh.pos[f[2]], col };
                fb.tri(&mvp, &n2w, light_dir, v0,v1,v2);
            }
        }
    }
}
