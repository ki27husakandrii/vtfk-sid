use std::time::Instant;

// --- РІВЕНЬ 1 (перенесено для наскрізного артефакту) ---
pub fn decode_fragment(log: String) -> String {
    let decoded = process(&log);
    format!("{} / оригінал: {}", decoded, log)
}

fn process(s: &str) -> String {
    s.to_uppercase()
}

// --- РІВЕНЬ 2: явна анотація часу життя 'a ---
pub fn pick_longer_coordinate<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

// --- РІВЕНЬ 3: версія ДО рефакторингу (4 зайві .clone()) ---
pub fn decode_all_unoptimized(fragments: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    for f in fragments.clone() {
        let up = f.clone().to_uppercase();
        result.push(up.clone());
    }
    result
}

// --- РІВЕНЬ 3: версія ПІСЛЯ рефакторингу (0 зайвих .clone(), позика &[String] та ітератор) ---
pub fn decode_all(fragments: &[String]) -> Vec<String> {
    fragments.iter().map(|f| f.to_uppercase()).collect()
}

pub fn measure_comparison() {
    let fragments: Vec<String> = (0..50_000).map(|i| format!("fragment-{i}")).collect();

    let t_before = Instant::now();
    let decoded_before = decode_all_unoptimized(fragments.clone());
    let dur_before = t_before.elapsed();

    let t_after = Instant::now();
    let decoded_after = decode_all(&fragments);
    let dur_after = t_after.elapsed();

    println!(
        "ДО рефакторингу (4x .clone()):   {} фрагментів за {:?}",
        decoded_before.len(),
        dur_before
    );
    println!(
        "ПІСЛЯ рефакторингу (0x .clone()): {} фрагментів за {:?}",
        decoded_after.len(),
        dur_after
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_fragment_smoke() {
        let out = decode_fragment(String::from("b7-coords"));
        assert!(out.contains("B7-COORDS"));
        assert!(out.contains("b7-coords"));
    }

    #[test]
    fn picks_the_longer_one() {
        assert_eq!(pick_longer_coordinate("50.45N", "30.5234E"), "30.5234E");
    }

    #[test]
    fn decode_all_keeps_order_and_case() {
        let input = vec![String::from("a1"), String::from("b2")];
        let out = decode_all(&input);
        assert_eq!(out, vec![String::from("A1"), String::from("B2")]);
    }
}
