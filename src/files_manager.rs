use serde::de::DeserializeOwned;
use std::fs;

pub fn read_json<T: DeserializeOwned>(filename: &str) -> Result<T, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(filename)?;
    let parsed = serde_json::from_str::<T>(&data)?;
    Ok(parsed)
}
