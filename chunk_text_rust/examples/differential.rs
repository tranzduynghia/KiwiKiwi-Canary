//! Test-only line protocol: limit and UTF-8 text as hex; output chunk hex.
#![forbid(unsafe_code)]
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.expect("read request");
        let (limit, hex) = line.split_once(' ').expect("request format");
        let bytes: Vec<u8> = hex
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let text = String::from_utf8(bytes).expect("UTF-8");
        let chunks = kiwikiwi_chunk_text::chunk_text(&text, limit.parse().unwrap());
        let output: Vec<String> = chunks
            .iter()
            .map(|chunk| {
                chunk
                    .as_bytes()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect()
            })
            .collect();
        println!("{}", output.join(" "));
    }
}
