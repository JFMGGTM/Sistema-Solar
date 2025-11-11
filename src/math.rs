use std::ops::{Add, Sub, Mul};

#[inline] pub fn clamp(v:f32,a:f32,b:f32)->f32{ v.max(a).min(b) }
#[inline] pub fn lerp(a:f32,b:f32,t:f32)->f32{ a + (b-a)*t }

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec2{ pub x:f32, pub y:f32 }
impl Vec2{ pub fn new(x:f32,y:f32)->Self{Self{x,y}} }

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3{ pub x:f32, pub y:f32, pub z:f32 }
impl Vec3{
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn mul(self,k:f32)->Self{Self::new(self.x*k,self.y*k,self.z*k)}
    pub fn dot(self,o:Self)->f32{ self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self,o:Self)->Self{
        Self::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z, self.x*o.y - self.y*o.x)
    }
    pub fn len(self)->f32{ self.dot(self).sqrt() }
    pub fn norm(self)->Self{ let l=self.len().max(1e-6); self.mul(1.0/l) }
}

/* Operadores: Vec3 + Vec3, Vec3 - Vec3, Vec3 * f32 */
impl Add for Vec3{
    type Output=Vec3;
    fn add(self, rhs:Vec3)->Vec3{ self.add(rhs) }
}
impl Sub for Vec3{
    type Output=Vec3;
    fn sub(self, rhs:Vec3)->Vec3{ self.sub(rhs) }
}
impl Mul<f32> for Vec3{
    type Output=Vec3;
    fn mul(self, k:f32)->Vec3{ self.mul(k) }
}

#[derive(Clone, Copy, Debug)]
pub struct Mat4{ pub m:[[f32;4];4] }
impl Mat4{
    pub fn identity()->Self{
        let mut m=[[0.0;4];4]; for i in 0..4{ m[i][i]=1.0; } Self{m}
    }
    pub fn translation(v:Vec3)->Self{
        let mut r=Self::identity(); r.m[0][3]=v.x; r.m[1][3]=v.y; r.m[2][3]=v.z; r
    }
    pub fn scale(s:Vec3)->Self{
        let mut r=Self::identity(); r.m[0][0]=s.x; r.m[1][1]=s.y; r.m[2][2]=s.z; r
    }
    pub fn rotation_y(a:f32)->Self{
        let (c,s)=(a.cos(),a.sin());
        Self{ m:[
            [ c,0.0, s,0.0],
            [0.0,1.0,0.0,0.0],
            [-s,0.0, c,0.0],
            [0.0,0.0,0.0,1.0]
        ]}
    }
    pub fn rotation_x(a:f32)->Self{
        let (c,s)=(a.cos(),a.sin());
        Self{ m:[
            [1.0,0.0,0.0,0.0],
            [0.0, c,-s,0.0],
            [0.0, s, c,0.0],
            [0.0,0.0,0.0,1.0]
        ]}
    }
    pub fn rotation_z(a:f32)->Self{
        let (c,s)=(a.cos(),a.sin());
        Self{ m:[
            [ c,-s,0.0,0.0],
            [ s, c,0.0,0.0],
            [0.0,0.0,1.0,0.0],
            [0.0,0.0,0.0,1.0]
        ]}
    }
    pub fn perspective(fov_y:f32, aspect:f32, znear:f32, zfar:f32)->Self{
        let f = 1.0/(0.5*fov_y).tan();
        let mut m=[[0.0;4];4];
        m[0][0]=f/aspect; m[1][1]=f;
        m[2][2]=(zfar+znear)/(znear-zfar);
        m[2][3]=(2.0*zfar*znear)/(znear-zfar);
        m[3][2]=-1.0;
        Self{m}
    }
    pub fn look_at(eye:Vec3, center:Vec3, up:Vec3)->Self{
        let f = center.sub(eye).norm();
        let s = f.cross(up).norm();
        let u = s.cross(f);
        let mut r=[[0.0;4];4];
        r[0][0]=s.x; r[0][1]=s.y; r[0][2]=s.z;
        r[1][0]=u.x; r[1][1]=u.y; r[1][2]=u.z;
        r[2][0]=-f.x; r[2][1]=-f.y; r[2][2]=-f.z;
        r[3][3]=1.0;
        let t=Mat4::translation(Vec3::new(-eye.x,-eye.y,-eye.z));
        Mat4{m:r} * t
    }
}
impl Mul<Mat4> for Mat4{
    type Output=Mat4;
    fn mul(self,o:Mat4)->Mat4{
        let mut r=[[0.0;4];4];
        for i in 0..4{ for j in 0..4{ for k in 0..4{ r[i][j]+=self.m[i][k]*o.m[k][j]; } } }
        Mat4{m:r}
    }
}
impl Mul<Vec3> for Mat4{
    type Output=Vec3;
    fn mul(self,v:Vec3)->Vec3{
        let x=self.m[0][0]*v.x + self.m[0][1]*v.y + self.m[0][2]*v.z + self.m[0][3];
        let y=self.m[1][0]*v.x + self.m[1][1]*v.y + self.m[1][2]*v.z + self.m[1][3];
        let z=self.m[2][0]*v.x + self.m[2][1]*v.y + self.m[2][2]*v.z + self.m[2][3];
        let w=self.m[3][0]*v.x + self.m[3][1]*v.y + self.m[3][2]*v.z + self.m[3][3];
        if w.abs()>1e-6 { Vec3::new(x/w,y/w,z/w) } else { Vec3::new(x,y,z) }
    }
}
