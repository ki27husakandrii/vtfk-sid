use sha2::{Digest, Sha256};

pub mod logscan;

pub trait DataSource {
    fn fetch(&self) -> Result<String, String>;
}

pub struct RealServerSource;

impl DataSource for RealServerSource {
    fn fetch(&self) -> Result<String, String> {
        Ok(String::from("vtfk_production_seed"))
    }
}

pub fn generate_key_from_source<T: DataSource>(source: &T) -> Result<String, String> {
    let raw_seed = source.fetch()?;
    if raw_seed.trim().is_empty() {
        return Err(String::from("Empty seed received from source"));
    }
    let mut hasher = Sha256::new();
    hasher.update(raw_seed.as_bytes());
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn generate_key(seed: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn main() {
    let real_source = RealServerSource;
    match generate_key_from_source(&real_source) {
        Ok(key) => println!("Generated Key: {}", key),
        Err(e) => eprintln!("Error: {}", e),
    }

    println!("\n--- Lab 05: Logscan Benchmark ---");
    logscan::measure_comparison();
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockDataSource {
        response: Result<String, String>,
    }

    impl DataSource for MockDataSource {
        fn fetch(&self) -> Result<String, String> {
            self.response.clone()
        }
    }

    #[test]
    fn generate_key_is_deterministic() {
        assert_eq!(generate_key("alpha"), generate_key("alpha"));
    }

    #[test]
    fn generate_key_differs_for_different_seed() {
        assert_ne!(generate_key("alpha"), generate_key("beta"));
    }

    #[test]
    fn generate_key_returns_sha256_length() {
        assert_eq!(generate_key("test").len(), 64);
    }

    #[test]
    fn test_mock_success_scenario() {
        let mock = MockDataSource { response: Ok(String::from("mocked_seed")) };
        assert!(generate_key_from_source(&mock).is_ok());
    }

    #[test]
    fn test_mock_empty_seed_error() {
        let mock = MockDataSource { response: Ok(String::from("")) };
        assert_eq!(generate_key_from_source(&mock).unwrap_err(), "Empty seed received from source");
    }

    #[test]
    fn test_mock_network_failure() {
        let mock = MockDataSource { response: Err(String::from("500 Error")) };
        assert_eq!(generate_key_from_source(&mock).unwrap_err(), "500 Error");
    }
}
