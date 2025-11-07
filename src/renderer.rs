use crate::math::Vec2;

pub struct Frame { pub w: usize, pub h: usize, pub buf: Vec<u32> }

impl Frame {
    pub fn new(w: usize, h: usize) -> Self { Self { w, h, buf: vec![0x000000; w*h] } }
    pub fn clear(&mut self, color: u32) { self.buf.fill(color); }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x>=0 && y>=0 && (x as usize) < self.w && (y as usize) < self.h {
            self.buf[y as usize * self.w + x as usize] = c;
        }
    }

    pub fn line(&mut self, a: (i32,i32), b: (i32,i32), c: u32) {
        let (mut x0, mut y0) = a; let (x1, y1) = b;
        let dx = (x1 - x0).abs(); let sx = if x0 < x1 {1} else {-1};
        let dy = -(y1 - y0).abs(); let sy = if y0 < y1 {1} else {-1};
        let mut err = dx + dy;
        loop {
            self.put(x0,y0,c);
            if x0==x1 && y0==y1 { break; }
            let e2 = 2*err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }

    pub fn circle_fill(&mut self, cx:i32, cy:i32, r:i32, col:u32) {
        let mut x = r; let mut y = 0; let mut err = 0;
        while x >= y {
            self.hline(cx - x, cx + x, cy + y, col);
            self.hline(cx - y, cx + y, cy + x, col);
            self.hline(cx - x, cx + x, cy - y, col);
            self.hline(cx - y, cx + y, cy - x, col);
            y += 1;
            if err <= 0 { err += 2*y + 1; }
            if err > 0 { x -= 1; err -= 2*x + 1; }
        }
    }

    pub fn circle_outline(&mut self, cx:i32, cy:i32, r:i32, col:u32) {
        let mut x = -r; let mut y = 0; let mut err = 2 - 2*r;
        while x <= 0 {
            self.put(cx - x, cy + y, col);
            self.put(cx - y, cy - x, col);
            self.put(cx + x, cy - y, col);
            self.put(cx + y, cy + x, col);
            let e2 = err;
            if e2 <= y { y += 1; err += y*2 + 1; }
            if e2 > x  { x += 1; err += x*2 + 1; }
        }
    }

    #[inline]
    fn hline(&mut self, x0:i32, x1:i32, y:i32, col:u32){
        let (mut a, mut b) = (x0.min(x1), x0.max(x1));
        if y<0 || (y as usize)>=self.h { return; }
        a = a.max(0); b = b.min(self.w as i32 - 1);
        for x in a..=b { self.put(x,y,col); }
    }

    pub fn tri(&mut self, p0:Vec2, p1:Vec2, p2:Vec2, col:u32){
        // raster simple por bounding box
        let minx = p0.x.min(p1.x).min(p2.x).floor() as i32;
        let maxx = p0.x.max(p1.x).max(p2.x).ceil() as i32;
        let miny = p0.y.min(p1.y).min(p2.y).floor() as i32;
        let maxy = p0.y.max(p1.y).max(p2.y).ceil() as i32;
        let area = edge(p0,p1,p2);
        if area.abs() < 1e-5 { return; }
        for y in miny..=maxy {
            for x in minx..=maxx {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(p1,p2,p) / area;
                let w1 = edge(p2,p0,p) / area;
                let w2 = edge(p0,p1,p) / area;
                if w0>=0.0 && w1>=0.0 && w2>=0.0 { self.put(x,y,col); }
            }
        }
        #[inline] fn edge(a:Vec2,b:Vec2,c:Vec2)->f32{ (c.x-a.x)*(b.y-a.y)-(c.y-a.y)*(b.x-a.x) }
    }
}
