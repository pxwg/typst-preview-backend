use std::io::{self, Read};

use serde::Serialize;
use typst_math_core::parse_body_text_spans;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BodyTextResponse {
    body_ranges: Vec<typst_math_core::TextSpan>,
}

fn main() {
    let mut source = String::new();
    if let Err(err) = io::stdin().read_to_string(&mut source) {
        eprintln!("failed to read stdin: {err}");
        std::process::exit(1);
    }

    let response = BodyTextResponse {
        body_ranges: parse_body_text_spans(&source),
    };

    match serde_json::to_string(&response) {
        Ok(json) => println!("{json}"),
        Err(err) => {
            eprintln!("failed to serialize result: {err}");
            std::process::exit(1);
        }
    }
}
