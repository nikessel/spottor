pub struct Port(pub u16); // FIRE

pub struct Ratio(pub f64); // FIRE

pub struct Name {
    pub text: String, // FIRE
}

pub struct Key<'a>(pub &'a str); // FIRE

pub mod inner {
    pub struct Id(pub i64); // FIRE
}
