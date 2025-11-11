use crate::math::{Vec3, Mat4};

pub struct Frame { pub w:usize, pub h:usize, pub buf:Vec<u32>, pub zbuf:Vec<f32> }

#[derive(Clone, Copy)]
pub struct Vtx { pub p:Vec3, pub n:Vec3, pub col:u32 }

impl Frame{
    pub fn new(w:usize,h:usize)->Self{
        Self{w,h,buf:vec![0x000010;w*h], zbuf:vec![f32::INFINITY;w*h]}
    }

    pub fn clear(&mut self, col:u32){
        self.buf.fill(col);
        self.zbuf.fill(f32::INFINITY);
    }

    #[inline]
    pub fn put(&mut self,x:i32,y:i32,c:u32){
        if x>=0 && y>=0 && (x as usize)<self.w && (y as usize)<self.h {
            self.buf[y as usize*self.w + x as usize]=c;
        }
    }

    #[inline]
    fn depth_test(&mut self,x:i32,y:i32,z:f32,c:u32){
        if x>=0 && y>=0 && (x as usize)<self.w && (y as usize)<self.h {
            let idx=y as usize*self.w + x as usize;
            if z < self.zbuf[idx] {
                self.zbuf[idx]=z;
                self.buf[idx]=c;
            }
        }
    }

    // Bresenham con i64 + saturación para evitar overflow
    pub fn line(&mut self, a:(i32,i32), b:(i32,i32), c:u32){
        const LIM:i32 = 20_000;
        let (x0, y0) = (a.0.clamp(-LIM, LIM), a.1.clamp(-LIM, LIM));
        let (x1, y1) = (b.0.clamp(-LIM, LIM), b.1.clamp(-LIM, LIM));

        let (mut x0i, mut y0i) = (x0 as i64, y0 as i64);
        let (x1i, y1i) = (x1 as i64, y1 as i64);

        let dx = (x1i - x0i).abs();
        let sx = if x0i < x1i { 1 } else { -1 };
        let dy = -(y1i - y0i).abs();
        let sy = if y0i < y1i { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.put(x0i as i32, y0i as i32, c);
            if x0i == x1i && y0i == y1i { break; }
            let e2 = 2*err;
            if e2 >= dy { err += dy; x0i += sx; }
            if e2 <= dx { err += dx; y0i += sy; }
        }
    }

    pub fn tri(&mut self, mvp:&Mat4, normal_to_world:&Mat4, light_dir:Vec3, v0:Vtx, v1:Vtx, v2:Vtx){
        // transformar a clip->ndc->pantalla
        let mut sp=[Vec3::new(0.0,0.0,0.0);3];
        let mut sn=[Vec3::new(0.0,0.0,0.0);3];
        for (i,v) in [v0,v1,v2].iter().enumerate(){
            let hp = *mvp * v.p;
            if !(hp.x.is_finite() && hp.y.is_finite() && hp.z.is_finite()) { return; }
            sp[i] = Vec3::new(
                (hp.x*0.5+0.5)*(self.w as f32),
                ( -hp.y*0.5+0.5)*(self.h as f32),
                hp.z
            );
            let n = *normal_to_world * v.n;
            sn[i] = n.norm();
        }
        // back-face cull
        let e0 = sp[1].sub(sp[0]);
        let e1 = sp[2].sub(sp[0]);
        if e0.x*e1.y - e0.y*e1.x <= 0.0 { return; }

        let minx=sp.iter().map(|p|p.x).fold(f32::INFINITY,f32::min).floor().max(0.0) as i32;
        let maxx=sp.iter().map(|p|p.x).fold(f32::NEG_INFINITY,f32::max).ceil().min(self.w as f32-1.0) as i32;
        let miny=sp.iter().map(|p|p.y).fold(f32::INFINITY,f32::min).floor().max(0.0) as i32;
        let maxy=sp.iter().map(|p|p.y).fold(f32::NEG_INFINITY,f32::max).ceil().min(self.h as f32-1.0) as i32;

        let area = edge(sp[0],sp[1],sp[2]);
        if area.abs()<1e-6 { return; }

        let cols=[v0.col,v1.col,v2.col];

        for y in miny..=maxy{
            for x in minx..=maxx{
                let p=Vec3::new(x as f32+0.5,y as f32+0.5,0.0);
                let w0=edge(sp[1],sp[2],p)/area;
                let w1=edge(sp[2],sp[0],p)/area;
                let w2=edge(sp[0],sp[1],p)/area;
                if w0>=0.0 && w1>=0.0 && w2>=0.0{
                    let z = w0*sp[0].z + w1*sp[1].z + w2*sp[2].z;
                    let n = sn[0].mul(w0).add(sn[1].mul(w1)).add(sn[2].mul(w2)).norm();
                    let base = mix_col(cols, w0,w1,w2);
                    // light_dir ya normalizado, no lo normalizamos por píxel
                    let diff = (n.dot(light_dir).max(0.05)).min(1.0);
                    let col = shade(base, diff);
                    self.depth_test(x,y,z,col);
                }
            }
        }

        #[inline] fn edge(a:Vec3,b:Vec3,c:Vec3)->f32{ (c.x-a.x)*(b.y-a.y)-(c.y-a.y)*(b.x-a.x) }
        #[inline] fn mix_col(cs:[u32;3],w0:f32,w1:f32,w2:f32)->u32{
            let (r0,g0,b0) = ((cs[0]>>16)&0xFF, (cs[0]>>8)&0xFF, cs[0]&0xFF);
            let (r1,g1,b1) = ((cs[1]>>16)&0xFF, (cs[1]>>8)&0xFF, cs[1]&0xFF);
            let (r2,g2,b2) = ((cs[2]>>16)&0xFF, (cs[2]>>8)&0xFF, cs[2]&0xFF);
            let r=(r0 as f32*w0 + r1 as f32*w1 + r2 as f32*w2) as u32;
            let g=(g0 as f32*w0 + g1 as f32*w1 + g2 as f32*w2) as u32;
            let b=(b0 as f32*w0 + b1 as f32*w1 + b2 as f32*w2) as u32;
            (r<<16)|(g<<8)|b
        }
        #[inline] fn shade(c:u32,f:f32)->u32{
            let r=((c>>16)&0xFF) as f32 * f;
            let g=((c>>8 )&0xFF) as f32 * f;
            let b=((c    )&0xFF) as f32 * f;
            ((r as u32)<<16)|((g as u32)<<8)|(b as u32)
        }
    }

    // --- texto 3x5 para FPS ---
    pub fn text3x5(&mut self, x:i32, y:i32, s:&str, col:u32){
        let mut cx=x;
        for ch in s.chars(){
            if ch==' ' { cx+=4; continue; }
            let g = glyph3x5(ch);
            for (row, bits) in g.iter().enumerate(){
                for colb in 0..3 {
                    if (bits >> (2-colb)) & 1 == 1 {
                        self.put(cx + colb as i32, y + row as i32, col);
                    }
                }
            }
            cx += 4; // 3 ancho + 1 espacio
        }
    }
}

#[inline]
fn glyph3x5(c:char)->[u8;5]{
    match c {
        '0'=>[0b111,0b101,0b101,0b101,0b111],
        '1'=>[0b010,0b110,0b010,0b010,0b111],
        '2'=>[0b111,0b001,0b111,0b100,0b111],
        '3'=>[0b111,0b001,0b111,0b001,0b111],
        '4'=>[0b101,0b101,0b111,0b001,0b001],
        '5'=>[0b111,0b100,0b111,0b001,0b111],
        '6'=>[0b111,0b100,0b111,0b101,0b111],
        '7'=>[0b111,0b001,0b010,0b100,0b100],
        '8'=>[0b111,0b101,0b111,0b101,0b111],
        '9'=>[0b111,0b101,0b111,0b001,0b111],
        'F'=>[0b111,0b100,0b110,0b100,0b100],
        'P'=>[0b110,0b101,0b110,0b100,0b100],
        'S'=>[0b011,0b100,0b010,0b001,0b110],
        ':'=>[0b000,0b010,0b000,0b010,0b000],
        '.'=>[0b000,0b000,0b000,0b000,0b010],
        _  =>[0,0,0,0,0]
    }
}
