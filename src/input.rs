use minifb::{Window, Key};

pub struct Keys{
    pub w:bool, pub a:bool, pub s:bool, pub d:bool,
    pub q:bool, pub e:bool,
    pub plus:bool, pub minus:bool,
    pub up:bool, pub down:bool, pub left:bool, pub right:bool,
    pub shift:bool,
    pub one:bool, pub two:bool, pub three:bool, pub four:bool, pub five:bool, pub zero:bool,
    pub c:bool, pub o:bool, pub r:bool, pub p:bool
}

impl Keys{
    pub fn read(win:&Window)->Self{
        Self{
            w:win.is_key_down(Key::W), a:win.is_key_down(Key::A),
            s:win.is_key_down(Key::S), d:win.is_key_down(Key::D),
            q:win.is_key_down(Key::Q), e:win.is_key_down(Key::E),
            plus:win.is_key_down(Key::Equal), minus:win.is_key_down(Key::Minus),
            up:win.is_key_down(Key::Up), down:win.is_key_down(Key::Down),
            left:win.is_key_down(Key::Left), right:win.is_key_down(Key::Right),
            shift:win.is_key_down(Key::LeftShift)||win.is_key_down(Key::RightShift),
            one:win.is_key_pressed(Key::Key1, minifb::KeyRepeat::No),
            two:win.is_key_pressed(Key::Key2, minifb::KeyRepeat::No),
            three:win.is_key_pressed(Key::Key3, minifb::KeyRepeat::No),
            four:win.is_key_pressed(Key::Key4, minifb::KeyRepeat::No),
            five:win.is_key_pressed(Key::Key5, minifb::KeyRepeat::No),
            zero:win.is_key_pressed(Key::Key0, minifb::KeyRepeat::No),
            c:win.is_key_pressed(Key::C, minifb::KeyRepeat::No),
            o:win.is_key_pressed(Key::O, minifb::KeyRepeat::No),
            r:win.is_key_pressed(Key::R, minifb::KeyRepeat::No),
            p:win.is_key_pressed(Key::P, minifb::KeyRepeat::No),
        }
    }
}
