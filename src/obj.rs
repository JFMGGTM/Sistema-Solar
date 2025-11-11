use crate::math::Vec3;

#[derive(Clone)]
pub struct Mesh{
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub idx: Vec<[usize;3]>,
}

impl Mesh{
    pub fn from_obj_str(s:&str)->Self{
        // Parser simple: v, vn, f (triángulos)
        let mut pos=Vec::new(); let mut nrm=Vec::new(); let mut idx=Vec::new();
        for line in s.lines(){
            let l=line.trim();
            if l.is_empty() || l.starts_with('#'){continue;}
            let mut it=l.split_whitespace();
            match it.next(){
                Some("v")=>{
                    let x: f32 = it.next().unwrap().parse().unwrap();
                    let y: f32 = it.next().unwrap().parse().unwrap();
                    let z: f32 = it.next().unwrap().parse().unwrap();
                    pos.push(Vec3::new(x,y,z));
                }
                Some("vn")=>{
                    let x: f32 = it.next().unwrap().parse().unwrap();
                    let y: f32 = it.next().unwrap().parse().unwrap();
                    let z: f32 = it.next().unwrap().parse().unwrap();
                    nrm.push(Vec3::new(x,y,z));
                }
                Some("f")=>{
                    // soporta: f v1//n1 v2//n2 v3//n3  o  f v1 v2 v3
                    let mut tri=[0usize;3]; let mut i=0usize;
                    for t in it{
                        let mut parts=t.split('/');
                        let vi:usize = parts.next().unwrap().parse().unwrap();
                        tri[i]=vi-1; i+=1;
                        if i>=3 { break; }
                    }
                    if i==3 { idx.push(tri); }
                }
                _=>{}
            }
        }
        Self{pos,nrm,idx}
    }
}
