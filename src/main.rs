use rand::seq::SliceRandom;
use rand::Rng;
use std::io::{self, Write};

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{}<>?/";
// Ambiguous-looking characters removed for the "Weak/Low" easy-to-type mode
const LOWER_SAFE: &str = "abcdefghjkmnpqrstuvwxyz";
const DIGITS_SAFE: &str = "23456789";

const WORDS: &[&str] = &[
    "apple", "river", "tiger", "cloud", "stone", "flame", "eagle", "brave",
    "delta", "ocean", "maple", "quiet", "sunny", "swift", "amber", "coral",
    "frost", "grape", "honey", "ivory", "jolly", "koala", "lemon", "mango",
    "noble", "olive", "peace", "quartz", "raven", "sable", "trail", "unity",
    "vivid", "wheat", "xenon", "yield", "zebra", "atlas", "birch", "cabin",
    "dune", "ember", "fable", "gulf", "haven", "isle", "jade", "kite",
    "lunar", "misty", "north", "opal", "pearl", "quest", "ridge", "storm",
];

#[derive(Clone, Copy, PartialEq)]
enum Category {
    Random,
    Strong,
    Weak,
    Memorable,
}

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn read_choice(msg: &str, min: u32, max: u32) -> u32 {
    loop {
        let input = prompt(msg);
        if let Ok(n) = input.parse::<u32>() {
            if n >= min && n <= max {
                return n;
            }
        }
        println!("Invalid choice. Enter a number between {} and {}.", min, max);
    }
}

fn gen_random(rng: &mut impl Rng, length: usize) -> String {
    let pool: Vec<char> = format!("{}{}{}", LOWER, UPPER, DIGITS).chars().collect();
    build_with_guarantees(rng, length, &pool, &[LOWER, UPPER, DIGITS])
}

fn gen_strong(rng: &mut impl Rng, length: usize) -> String {
    let pool: Vec<char> = format!("{}{}{}{}", LOWER, UPPER, DIGITS, SYMBOLS).chars().collect();
    build_with_guarantees(rng, length, &pool, &[LOWER, UPPER, DIGITS, SYMBOLS])
}

fn gen_weak(rng: &mut impl Rng, length: usize) -> String {
    let pool: Vec<char> = format!("{}{}", LOWER_SAFE, DIGITS_SAFE).chars().collect();
    (0..length).map(|_| *pool.choose(rng).unwrap()).collect()
}

fn build_with_guarantees(
    rng: &mut impl Rng,
    length: usize,
    pool: &[char],
    required_sets: &[&str],
) -> String {
    let len = length.max(required_sets.len());
    let mut chars: Vec<char> = Vec::with_capacity(len);

    for set in required_sets {
        let set_chars: Vec<char> = set.chars().collect();
        chars.push(*set_chars.choose(rng).unwrap());
    }
    for _ in chars.len()..len {
        chars.push(*pool.choose(rng).unwrap());
    }
    chars.shuffle(rng);
    chars.into_iter().collect()
}

fn gen_memorable(rng: &mut impl Rng, word_count: usize) -> String {
    let mut chosen: Vec<String> = Vec::with_capacity(word_count);
    for _ in 0..word_count {
        let w = WORDS.choose(rng).unwrap();
        let mut c = w.chars();
        let cap: String = match c.next() {
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            None => String::new(),
        };
        chosen.push(cap);
    }
    let separators = ["-", "_", "."];
    let sep = separators.choose(rng).unwrap();
    let number: u32 = rng.gen_range(10..99);
    let symbol_chars: Vec<char> = SYMBOLS.chars().collect();
    let sym = symbol_chars.choose(rng).unwrap();
    format!("{}{}{}{}", chosen.join(sep), number, sep, sym)
}

fn strength_label(pw: &str) -> &'static str {
    let len = pw.chars().count();
    let has_lower = pw.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = pw.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = pw.chars().any(|c| c.is_ascii_digit());
    let has_symbol = pw.chars().any(|c| !c.is_ascii_alphanumeric());
    let variety = [has_lower, has_upper, has_digit, has_symbol]
        .iter()
        .filter(|x| **x)
        .count();

    if len >= 16 && variety >= 3 {
        "Very Strong"
    } else if len >= 12 && variety >= 3 {
        "Strong"
    } else if len >= 8 && variety >= 2 {
        "Medium"
    } else {
        "Weak"
    }
}

fn main() {
    let mut rng = rand::thread_rng();

    println!("=====================================");
    println!("     Rust Password Generator CLI");
    println!("=====================================\n");

    println!("Select category:");
    println!("  1. Random      (e.g. ADsSx1B7)");
    println!("  2. Strong      (e.g. @13Z!qA9$)");
    println!("  3. Weak / Low  (simple, easy to type)");
    println!("  4. Memorable   (word based, e.g. Tiger-Ocean47.)");
    let category_choice = read_choice("\nEnter choice [1-4]: ", 1, 4);

    let category = match category_choice {
        1 => Category::Random,
        2 => Category::Strong,
        3 => Category::Weak,
        _ => Category::Memorable,
    };

    let length: usize;
    let word_count: usize;

    if category == Category::Memorable {
        println!("\nHow many words in the passphrase?");
        println!("  1. 3 words");
        println!("  2. 4 words");
        println!("  3. 5 words");
        println!("  4. Custom");
        let wc_choice = read_choice("Enter choice [1-4]: ", 1, 4);
        word_count = match wc_choice {
            1 => 3,
            2 => 4,
            3 => 5,
            _ => {
                let n = read_choice("Enter number of words (2-10): ", 2, 10);
                n as usize
            }
        };
        length = 0;
    } else {
        println!("\nSelect length:");
        println!("  1. 4 characters");
        println!("  2. 6 characters");
        println!("  3. 8 characters");
        println!("  4. 16 characters");
        println!("  5. 32 characters");
        println!("  6. Custom");
        let len_choice = read_choice("Enter choice [1-6]: ", 1, 6);
        length = match len_choice {
            1 => 4,
            2 => 6,
            3 => 8,
            4 => 16,
            5 => 32,
            _ => {
                let n = read_choice("Enter custom length (4-128): ", 4, 128);
                n as usize
            }
        };
        word_count = 0;
    }

    let quantity = read_choice("\nHow many passwords to generate? [1-50]: ", 1, 50);

    println!("\n--- Generated Passwords ---\n");
    for i in 1..=quantity {
        let pw = match category {
            Category::Random => gen_random(&mut rng, length),
            Category::Strong => gen_strong(&mut rng, length),
            Category::Weak => gen_weak(&mut rng, length),
            Category::Memorable => gen_memorable(&mut rng, word_count),
        };
        println!("{:>2}. {}   [{}]", i, pw, strength_label(&pw));
    }
    println!("\nDone.");
}
