use std::io::{self, BufRead};
fn main() {
    let (mut ok, mut bad) = (0usize, 0usize);
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line.contains("\"INVOICE_DIR\"") { ok += 1; } else { bad += 1; }
    }
    println!("valid={} invalid={}", ok, bad);
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
