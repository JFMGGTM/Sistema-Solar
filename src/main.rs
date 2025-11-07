mod math; mod renderer; mod camera; mod scene; mod input;

use minifb::{Window, WindowOptions};
use std::time::{Instant, Duration};
use math::Vec2;
use renderer::Frame;

const W: usize = 900;
const H: usize = 600;
const BG: u32 = 0x000010;

fn main() {
    let mut win = Window::new("Solcito | WASD mover, +/- zoom, [1-5] warp, Shift+[1-5] anim, C seguir, O orbits, R reset",
                              W, H, WindowOptions::default()).unwrap();
    let mut fb = Frame::new(W,H);
    let mut cam = camera::Camera::new();
    cam.zoom = 1.0;

    let mut sys = scene::System::demo();
    let mut follow: Option<usize> = Some(2); // Tierra default
    let mut last = Instant::now();
    let mut acc = Duration::from_millis(0);
    let step = Duration::from_millis(16);

    while win.is_open() {
        let now = Instant::now();
        let dtf = (now - last).as_secs_f32();
        last = now;
        acc += Duration::from_secs_f32(dtf);

        // input
        let k = input::Keys::read(&win);
        if k.c { follow = match follow { None => Some(0), Some(i) => Some((i+1)%sys.bodies.len()) }; }
        if k.o { sys.show_orbits = !sys.show_orbits; }
        if k.r { cam = camera::Camera::new(); follow = Some(2); cam.zoom = 1.0; }

        let speed = 120.0 / cam.zoom.max(0.4);
        let mut v = Vec2::new(0.0,0.0);
        if k.w { v.y -= speed; }
        if k.s { v.y += speed; }
        if k.a { v.x -= speed; }
        if k.d { v.x += speed; }
        cam.vel = v;

        if k.plus { cam.zoom *= 1.02; }
        if k.minus { cam.zoom *= 0.98; }

        // warps 1..5
        for (press, idx) in [(k.one,1usize),(k.two,2),(k.three,3),(k.four,4),(k.five,5)] {
            if press {
                let dst = if idx==0 { Vec2::new(0.0,0.0) } else { sys.body_pos(idx) };
                let safe = safe_cam_pos(dst, sys.bodies[idx].radius);
                cam.warp_anim = k.shift;
                if cam.warp_anim { cam.animated_warp(safe); } else { cam.instant_warp(safe); }
                follow = Some(idx);
            }
        }

        // fixed step
        while acc >= step {
            sys.update(step.as_secs_f32());
            if let Some(i) = follow {
                // cámara sigue pero con distancia segura
                let p = if i==0 { Vec2::new(0.0,0.0) } else { sys.body_pos(i) };
                let p = safe_cam_pos(p, sys.bodies[i].radius);
                if cam.warp_t >= 1.0 { // no molestar warp anim
                    let to = p.sub(cam.pos).mul(0.1);
                    cam.pos = cam.pos.add(to);
                }
            }
            cam.update(step.as_secs_f32());
            // colisión con planetas (no atravesar)
            avoid_collisions(&mut cam, &sys);
            acc -= step;
        }

        // draw
        fb.clear(BG);
        draw_sky(&mut fb, &sys);
        if sys.show_orbits { draw_orbits(&mut fb, &sys, &cam); }
        draw_bodies(&mut fb, &sys, &cam);
        draw_ship(&mut fb, &cam);

        win.update_with_buffer(&fb.buf, W, H).unwrap();
    }
}

fn world_to_screen(p:Vec2, cam:&camera::Camera) -> (i32,i32) {
    let x = ( (p.x - cam.pos.x) * cam.zoom ) + (W as f32)*0.5;
    let y = ( (p.y - cam.pos.y) * cam.zoom ) + (H as f32)*0.5;
    (x as i32, y as i32)
}

fn safe_cam_pos(center:Vec2, radius:f32) -> Vec2 {
    // dejar la cam un pelo afuera del planeta
    center.add(math::Vec2::new(radius*1.8, 0.0))
}

fn avoid_collisions(cam:&mut camera::Camera, sys:&scene::System){
    for b in &sys.bodies {
        let center = if b.orbit_r==0.0 { math::Vec2::new(0.0,0.0) }
                     else { math::Vec2::new(b.orbit_r*b.theta.cos(), b.orbit_r*b.theta.sin()) };
        let to = cam.pos.sub(center);
        let d = to.len();
        let min_d = b.radius*1.4;
        if d < min_d {
            let dir = to.norm();
            cam.pos = center.add(dir.mul(min_d));
        }
    }
}

fn draw_sky(fb:&mut Frame, sys:&scene::System){
    for s in &sys.stars {
        fb.put(s.x, s.y, s.c);
    }
}

fn draw_orbits(fb:&mut Frame, sys:&scene::System, cam:&camera::Camera){
    for (i,b) in sys.bodies.iter().enumerate() {
        if i==0 || b.orbit_r<=1.0 { continue; }
        let steps = (64.0 * (b.orbit_r/60.0).sqrt()).clamp(48.0, 256.0) as i32;
        let mut prev = None;
        for k in 0..=steps {
            let t = (k as f32 / steps as f32) * std::f32::consts::TAU;
            let p = math::Vec2::new(b.orbit_r*t.cos(), b.orbit_r*t.sin());
            let (x,y) = world_to_screen(p, cam);
            if let Some((px,py)) = prev { fb.line((px,py),(x,y), 0x202038); }
            prev = Some((x,y));
        }
    }
}

fn draw_bodies(fb:&mut Frame, sys:&scene::System, cam:&camera::Camera){
    for (i,b) in sys.bodies.iter().enumerate() {
        let p = if i==0 { math::Vec2::new(0.0,0.0) } else { sys.body_pos(i) };
        let (x,y) = world_to_screen(p, cam);
        let r = (b.radius * cam.zoom).max(1.0) as i32;
        fb.circle_fill(x,y,r, darken(b.color, 0.9));
        fb.circle_fill(x,y,(r as f32*0.92) as i32, b.color);
        // marquita de rotación
        let ang = b.spin;
        let tip = math::Vec2::new((r as f32*0.9)*ang.cos(), (r as f32*0.9)*ang.sin());
        fb.line((x,y), (x+tip.x as i32, y+tip.y as i32), 0x000000);
    }
}

fn draw_ship(fb:&mut Frame, cam:&camera::Camera){
    // nave pegada al centro de pantalla
    let center = math::Vec2::new((W as f32)*0.5, (H as f32)*0.5);
    let dir = cam.vel.norm();
    let fwd = if cam.vel.len()>0.1 { dir } else { math::Vec2::new(1.0,0.0) };
    let left = math::Vec2::new(-fwd.y, fwd.x);
    let s = 10.0;
    let p0 = center.add(fwd.mul(s*1.6));
    let p1 = center.add(left.mul(s)).sub(fwd.mul(s*0.8));
    let p2 = center.sub(left.mul(s)).sub(fwd.mul(s*0.8));
    fb.tri(p0, p1, p2, 0xFFFFFF);
    fb.tri(p0.mul(0.999), p1.mul(0.999), p2.mul(0.999), 0xB0C4DE);
}

fn darken(c:u32, k:f32)->u32{
    let r = ((c>>16)&0xFF) as f32 * k;
    let g = ((c>>8 )&0xFF) as f32 * k;
    let b = ((c    )&0xFF) as f32 * k;
    ((r as u32)<<16) | ((g as u32)<<8) | (b as u32)
}
