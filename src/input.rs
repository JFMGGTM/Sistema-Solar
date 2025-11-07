use minifb::{Window, Key};

pub struct Keys { pub w:bool, pub a:bool, pub s:bool, pub d:bool, pub plus:bool, pub minus:bool,
    pub shift:bool, pub one:bool, pub two:bool, pub three:bool, pub four:bool, pub five:bool,
    pub c:bool, pub o:bool, pub r:bool }

impl Keys {
    pub fn read(win:&Window) -> Self {
        Self {
            w: win.is_key_down(Key::W),
            a: win.is_key_down(Key::A),
            s: win.is_key_down(Key::S),
            d: win.is_key_down(Key::D),
            plus: win.is_key_down(Key::Equal),
            minus: win.is_key_down(Key::Minus),
            shift: win.is_key_down(Key::LeftShift) || win.is_key_down(Key::RightShift),
            one: win.is_key_pressed(Key::Key1, minifb::KeyRepeat::No),
            two: win.is_key_pressed(Key::Key2, minifb::KeyRepeat::No),
            three: win.is_key_pressed(Key::Key3, minifb::KeyRepeat::No),
            four: win.is_key_pressed(Key::Key4, minifb::KeyRepeat::No),
            five: win.is_key_pressed(Key::Key5, minifb::KeyRepeat::No),
            c: win.is_key_pressed(Key::C, minifb::KeyRepeat::No),
            o: win.is_key_pressed(Key::O, minifb::KeyRepeat::No),
            r: win.is_key_pressed(Key::R, minifb::KeyRepeat::No),
        }
    }
}
