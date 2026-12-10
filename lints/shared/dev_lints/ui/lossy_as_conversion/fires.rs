#[repr(u8)]
enum E { A, B }

pub fn f(x: u64, y: u8, e: E, s: &[u8; 2]) -> (u32, u64, i64, u16, &[u8]) {
    let narrowed = x as u32; // FIRE
    let widened = y as u64; // no fire
    let signed = x as i64; // FIRE
    let repr = e as u16; // no fire
    let coerced = s as &[u8]; // no fire
    (narrowed, widened, signed, repr, coerced)
}
