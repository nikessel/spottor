#[derive(Debug)]
pub struct Empty;

pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() { // FIRE
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

pub fn first_word(text: &str) -> Result<&str, Empty> {
    if text.is_empty() { // FIRE
        return Err(Empty);
    }
    Ok(text.split(' ').next().unwrap_or(text))
}

pub fn owned(names: Vec<String>, label: String) -> usize {
    if names.is_empty() { // FIRE
        panic!("no names");
    }
    if label.is_empty() { // FIRE
        eprintln!("no label");
        panic!("no label for {}", names.len());
    }
    names.len()
}

pub fn by_ref(names: &Vec<String>) -> Result<usize, Empty> {
    if names.is_empty() { return Err(Empty) } // FIRE
    Ok(names.len())
}
