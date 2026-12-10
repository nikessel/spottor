use std::num::ParseIntError;

pub fn fallbacks(text: &str, r: Result<u16, ParseIntError>) -> (u16, u16, u16, u16, u16, u16) {
    let a = text.parse::<u16>().unwrap_or(8080); // FIRE
    let b = text.parse::<u16>().unwrap_or_default(); // FIRE
    let c = text.parse::<u16>().unwrap_or_else(|_| 1); // FIRE
    let d = r.clone().unwrap_or_else(|_err| 2); // FIRE
    let e = text.parse::<u16>().ok().unwrap_or(3); // FIRE
    let f = r.ok().unwrap_or_default(); // FIRE
    (a, b, c, d, e, f)
}

pub fn by_ref(r: &Result<u16, ParseIntError>) -> u16 {
    r.clone().unwrap_or(0) // FIRE
}
