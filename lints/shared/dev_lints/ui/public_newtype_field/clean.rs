//! Private and restricted fields, other inner types, more than one field, and types not
//! exported.
pub struct Port(u16);

impl Port {
    pub fn new(n: u16) -> Option<Self> {
        (n > 0).then_some(Self(n))
    }

    pub fn get(&self) -> u16 {
        self.0
    }
}

pub struct Count(pub(crate) usize);

pub struct Flag(pub bool);

pub struct Letter(pub char);

pub struct Names(pub Vec<String>);

pub struct Wrapper<T>(pub T);

pub struct Pair(pub u8, pub u8);

pub struct Labeled {
    pub name: String,
    pub line: u32,
}

struct Private(pub u16);

mod hidden {
    pub struct NotReachable(pub String);
}

pub fn use_them(p: Private, h: hidden::NotReachable) -> (u16, String) {
    (p.0, h.0)
}
