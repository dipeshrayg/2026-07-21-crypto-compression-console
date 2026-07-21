//! Main file for the Rust-based CLI tool for cryptography and data compression.
//! This tool is designed to encode, decode, and compress data interactively.

use std::env;
use std::fs;
use std::io::{self, Write};
use termion::color;
use termion::style;

/// Parses command-line arguments and returns the operation and input data.
fn parse_args() -> (String, String, Option<u8>) {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "{}Usage:{} {} <operation: encode|decode> <input> [compression_level (1-9)]",
            color::Fg(color::Red),
            style::Reset,
            args[0]
        );
        std::process::exit(1);
    }

    let operation = args[1].clone();
    let input = args[2].clone();
    let compression_level = if args.len() > 3 {
        Some(args[3].parse::<u8>().unwrap_or_else(|_| {
            eprintln!(
                "{}Invalid compression level. Please provide a value between 1 and 9.{}",
                color::Fg(color::Red),
                style::Reset
            );
            std::process::exit(1);
        }))
    } else {
        None
    };

    (operation, input, compression_level)
}

/// Encodes or decodes the provided input based on the operation specified.
fn encode_decode(operation: &str, input: &str, compression_level: Option<u8>) -> String {
    match operation {
        "encode" => {
            let encoded = base64::encode(input);
            if let Some(level) = compression_level {
                let compressed = compress_data(&encoded, level);
                format!("{} [Compressed: {}]", compressed, level)
            } else {
                encoded
            }
        }
        "decode" => {
            match base64::decode(input) {
                Ok(decoded_bytes) => {
                    match String::from_utf8(decoded_bytes) {
                        Ok(decoded_str) => decoded_str,
                        Err(_) => {
                            eprintln!(
                                "{}Error:{} Decoded data is not valid UTF-8.",
                                color::Fg(color::Red),
                                style::Reset
                            );
                            std::process::exit(1);
                        }
                    }
                }
                Err(_) => {
                    eprintln!(
                        "{}Error:{} Failed to decode input. Please provide valid Base64 encoded data.",
                        color::Fg(color::Red),
                        style::Reset
                    );
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!(
                "{}Error:{} Unknown operation '{}'. Use 'encode' or 'decode'.",
                color::Fg(color::Red),
                style::Reset,
                operation
            );
            std::process::exit(1);
        }
    }
}

/// Compresses data using a simple RLE (Run-Length Encoding) method.
fn compress_data(data: &str, level: u8) -> String {
    let mut compressed = String::new();
    let mut chars = data.chars().peekable();

    while let Some(current) = chars.next() {
        let mut count = 1;

        while let Some(&next) = chars.peek() {
            if next == current {
                count += 1;
                chars.next();
            } else {
                break;
            }
        }

        compressed.push(current);
        if count > 1 {
            compressed.push_str(&format!("{}", count));
        }

        if count > level as usize {
            eprintln!(
                "{}Warning:{} Compression level exceeded for character '{}'.",
                color::Fg(color::Yellow),
                style::Reset,
                current
            );
        }
    }

    compressed
}

/// Visualizes the encoded or decoded results in the CLI.
fn visualize_results(operation: &str, result: &str) {
    println!(
        "{}{} Result:{}\n{}",
        color::Fg(color::Green), operation.to_uppercase(), style::Reset, result
    );
}

fn main() {
    // Parse command-line arguments
    let (operation, input, compression_level) = parse_args();

    // Perform encoding or decoding
    let result = encode_decode(&operation, &input, compression_level);

    // Visualize the result in the terminal
    visualize_results(&operation, &result);
}