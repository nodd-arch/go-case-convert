use std::io::{self, Write};

fn main() {
    println!("=== Text Case Converter ===");
    println!("Available formats:");
    println!("  sc - Sentence case");
    println!("  lc - lower case");
    println!("  uc - UPPER CASE");
    println!("  cc - Capitalized Case");
    println!("  tc - Title Case");
    println!("  ac - aLtErNaTiNg CaSe");
    println!("  q  - Quit");
    println!();

    loop {
        // Get input text
        print!("Enter text to convert (or 'q' to quit): ");
        io::stdout().flush().unwrap();

        let mut input_text = String::new();
        io::stdin().read_line(&mut input_text).unwrap();
        let input_text = input_text.trim();

        if input_text.eq_ignore_ascii_case("q") {
            println!("Goodbye!");
            break;
        }

        if input_text.is_empty() {
            println!("No text entered. Please try again.\n");
            continue;
        }

        // Get desired format
        print!("Enter format (sc/lc/uc/cc/tc/ac/q): ");
        io::stdout().flush().unwrap();

        let mut format = String::new();
        io::stdin().read_line(&mut format).unwrap();
        let format = format.trim().to_lowercase();

        if format == "q" {
            println!("Goodbye!");
            break;
        }

        // Convert text based on format
        let output = match format.as_str() {
            "sc" => sentence_case(input_text),
            "lc" => input_text.to_lowercase(),
            "uc" => input_text.to_uppercase(),
            "cc" => capitalized_case(input_text),
            "tc" => title_case(input_text),
            "ac" => alternating_case(input_text),
            _ => {
                println!("Invalid format. Please try again.\n");
                continue;
            }
        };

        println!("\nConverted text:");
        println!("{}", output);

        // Copy to clipboard
        match copy_to_clipboard(&output) {
            Ok(_) => println!("✓ Copied to clipboard!\n"),
            Err(e) => println!("⚠ Could not copy to clipboard: {}\n", e),
        }
    }
}

fn sentence_case(text: &str) -> String {
    let mut result = String::new();
    let mut new_sentence = true;

    for ch in text.chars() {
        if new_sentence && ch.is_alphabetic() {
            result.push(ch.to_uppercase().next().unwrap());
            new_sentence = false;
        } else {
            result.push(ch.to_lowercase().next().unwrap());
        }

        if ch == '.' || ch == '!' || ch == '?' {
            new_sentence = true;
        }
    }

    result
}

fn capitalized_case(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn title_case(text: &str) -> String {
    let small_words = ["a", "an", "and", "as", "at", "but", "by", "for", "in", "of", "on", "or", "the", "to"];

    text.split_whitespace()
        .enumerate()
        .map(|(i, word)| {
            let lower = word.to_lowercase();
            if i == 0 || !small_words.contains(&lower.as_str()) {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                    }
                }
            } else {
                lower
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn alternating_case(text: &str) -> String {
    text.chars()
        .enumerate()
        .map(|(i, ch)| {
            if i % 2 == 0 {
                ch.to_lowercase().next().unwrap()
            } else {
                ch.to_uppercase().next().unwrap()
            }
        })
        .collect()
}

fn copy_to_clipboard(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let mut child = Command::new("clip")
            .stdin(std::process::Stdio::piped())
            .spawn()?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        child.wait()?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        return Err("Clipboard support only implemented for Windows".into());
    }

    Ok(())
}
