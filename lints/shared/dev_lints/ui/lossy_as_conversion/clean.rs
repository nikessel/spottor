//! Casts that cannot lose information, and the conversions that replace lossy ones.
#[repr(u8)]
pub enum E {
    A,
    B,
}

pub fn widen(y: u8, z: i16, e: E, s: &[u8; 2]) -> (u64, i64, u16, &[u8]) {
    (y as u64, z as i64, e as u16, s as &[u8])
}

pub fn checked(x: u64) -> Option<u32> {
    u32::try_from(x).ok()
}

pub fn as_dyn(x: &u8) -> &dyn core::fmt::Debug {
    x as &dyn core::fmt::Debug
}
