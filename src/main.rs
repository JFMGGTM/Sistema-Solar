mod math; mod renderer; mod camera; mod scene; mod input; mod obj;

use minifb::{Window, WindowOptions};
use std::time::{Instant, Duration};
use math::{Vec3, Mat4};
use renderer::Frame;

const W:usize=1024; const H:usize=640; const BG:u32=0x000010;

fn main(){
    let mut win = Window::new(
        "Solcito 3D | WASD/QE mover, Flechas rotar, +/- FOV, [0-5] warp (Shift anim), C seguir, O orbits, P plano, R reset",
        W, H, WindowOptions::default()).unwrap();

    let mut fb=Frame::new(W,H);
    let mut cam = camera::Camera::new();
    let mut sys = scene::System::demo(W,H);
    let mut follow: Option<usize> = None;

    // nave (OBJ simple)
    let ship_str = include_str!("../assets/ship.obj");
    let ship = obj::Mesh::from_obj_str(ship_str);
    let ship_col = 0xFFFFFF;

    let mut last=Instant::now();
    let mut acc=Duration::from_millis(0);
    let step=Duration::from_millis(16);

    // FPS suavizado
    let mut fps_ema: f32 = 0.0;

    while win.is_open(){
        let now=Instant::now();
        let mut dt=(now-last).as_secs_f32();
        last=now;

        // clamp para evitar “saltos” y bucles largos cuando hay picos
        if dt>0.05 { dt=0.05; }
        acc+=Duration::from_secs_f32(dt);

        // FPS EMA
        let inst = if dt>0.0 { 1.0/dt } else { 0.0 };
        fps_ema = if fps_ema==0.0 { inst } else { fps_ema*0.9 + inst*0.1 };

        let k = input::Keys::read(&win);
        if k.o { sys.show_orbits=!sys.show_orbits; }
        if k.p { cam.plane_only = !cam.plane_only; }
        if k.r { cam=camera::Camera::new(); follow=None; }
        if k.c { follow = match follow { None=>Some(0), Some(i)=>Some((i+1)%sys.bodies.len())}; }

        let speed= if k.shift { 180.0 } else { 90.0 };
        let mut vel = Vec3::new(0.0,0.0,0.0);
        if k.w { vel = vel + cam.forward()* speed; }
        if k.s { vel = vel + cam.forward()*-speed; }
        if k.a { vel = vel + cam.right()  *-speed; }
        if k.d { vel = vel + cam.right()  * speed; }
        if k.q { vel = vel + Vec3::new(0.0,-speed,0.0); }
        if k.e { vel = vel + Vec3::new(0.0, speed,0.0); }
        cam.vel = vel;

        if k.plus { cam.fov *= 0.98; }
        if k.minus{ cam.fov *= 1.02; }

        // rotación con flechas
        if k.left  { cam.yaw   -= 1.4*dt; }
        if k.right { cam.yaw   += 1.4*dt; }
        if k.up    { cam.pitch -= 1.0*dt; }
        if k.down  { cam.pitch += 1.0*dt; }

        // warps 0..5 (0 = Sol)
        for (press, idx) in [(k.zero,0usize),(k.one,1),(k.two,2),(k.three,3),(k.four,4),(k.five,5)] {
            if press {
                let dst = if idx==0 { Vec3::new(0.0,0.0,0.0) } else { sys.body_pos(idx) };
                let safe = safe_cam_pos(dst, sys.bodies[idx].radius);
                cam.warp_anim = k.shift;
                if cam.warp_anim { cam.animated_warp(safe); } else { cam.instant_warp(safe); }
                follow = Some(idx);
            }
        }

        while acc>=step{
            sys.update(step.as_secs_f32());
            if let Some(i)=follow{
                let dst = safe_cam_pos(sys.body_pos(i), sys.bodies[i].radius*1.8);
                if cam.warp_done(){
                    let to = dst - cam.pos;
                    cam.pos = cam.pos + to * 0.12;
                }
            }
            cam.update(step.as_secs_f32());
            avoid_collisions(&mut cam, &sys);
            acc -= step;
        }

        // dibujar
        fb.clear(BG);
        let proj = Mat4::perspective(cam.fov, W as f32/H as f32, 0.1, 4000.0);
        let view = cam.view();
        let light_dir = Vec3::new(1.0,1.0,0.2).norm();

        sys.draw(&mut fb, &proj, &view, light_dir);

        // nave pegada a cámara (un poco al frente)
        let ship_m = Mat4::translation(cam.pos + cam.forward()*30.0)
                   * Mat4::rotation_y(cam.yaw) * Mat4::rotation_x(cam.pitch)
                   * Mat4::scale(Vec3::new(8.0,8.0,8.0));
        let ship_mvp = proj * view * ship_m;
        for f in &ship.idx{
            let v0 = renderer::Vtx{ p:ship.pos[f[0]], n:ship.pos[f[0]], col:ship_col };
            let v1 = renderer::Vtx{ p:ship.pos[f[1]], n:ship.pos[f[1]], col:ship_col };
            let v2 = renderer::Vtx{ p:ship.pos[f[2]], n:ship.pos[f[2]], col:ship_col };
            fb.tri(&ship_mvp, &ship_m, light_dir, v0,v1,v2);
        }

        // FPS en esquina
        fb.text3x5(8, 8, &format!("FPS:{:.1}", fps_ema), 0xA0FFB0);

        win.update_with_buffer(&fb.buf, W, H).unwrap();
    }
}

fn safe_cam_pos(center:math::Vec3, radius:f32)->math::Vec3{
    center + math::Vec3::new(radius*2.6, radius*0.8, radius*2.6)
}

fn avoid_collisions(cam:&mut camera::Camera, sys:&scene::System){
    for b in &sys.bodies {
        let center = if b.orbit_r==0.0 {
            math::Vec3::new(0.0,0.0,0.0)
        } else {
            let p = math::Vec3::new(b.orbit_r * b.theta.cos(), 0.0, b.orbit_r * b.theta.sin());
            math::Mat4::rotation_x(b.incl) * p
        };
        let to = cam.pos - center;
        let d = to.len();
        let min_d = b.radius*2.0 + 4.0;
        if d < min_d {
            let dir = to.norm();
            cam.pos = center + dir*min_d;
            cam.vel = math::Vec3::new(0.0,0.0,0.0);
        }
    }
}
