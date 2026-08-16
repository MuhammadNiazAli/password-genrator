# Password Generator (Rust CLI)

Interactive command-line password generator built in Rust. Shows systems-level
Rust skills — great for a GitHub portfolio piece.

## Features

- **4 categories**
  1. **Random** — mixed upper/lower/digits (e.g. `ADsSx1B7`)
  2. **Strong** — upper/lower/digits/symbols, guaranteed mix (e.g. `@13Z!qA9$`)
  3. **Weak / Low** — simple lowercase + digits, easy to type
  4. **Memorable** — word-based passphrase (e.g. `Tiger-Ocean47.`)
- **Length presets**: 4 / 6 / 8 / 16 / 32, or custom (4–128)
- **Word count** presets for memorable mode: 3 / 4 / 5, or custom
- **Bulk generation**: generate up to 50 passwords in one run
- **Strength label** shown next to every generated password
  (Weak / Medium / Strong / Very Strong)

## Requirements

- Rust + Cargo (install from https://rustup.rs if you don't have it)

## Build & Run

```bash
cd password_generator
cargo build --release
./target/release/password_generator
```

Or run directly during development:

```bash
cargo run
```

## Example session

```
Select category:
  1. Random      (e.g. ADsSx1B7)
  2. Strong      (e.g. @13Z!qA9$)
  3. Weak / Low  (simple, easy to type)
  4. Memorable   (word based, e.g. Tiger-Ocean47.)

Enter choice [1-4]: 2

Select length:
  1. 4 characters
  2. 6 characters
  3. 8 characters
  4. 16 characters
  5. 32 characters
  6. Custom
Enter choice [1-6]: 4

How many passwords to generate? [1-50]: 3

--- Generated Passwords ---

 1. D9F9=JhmLtIk[el>   [Very Strong]
 2. 67@U-eZ@wb}7QKJZ   [Very Strong]
 3. Ke0[4WG&l<Nh$sEb   [Very Strong]
```

## Project structure

```
password_generator/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs
```

## Ideas to extend (good for future GitHub commits)

- Add `clap` for non-interactive flag-based usage (`--category strong --length 16`)
- Copy generated password to clipboard (`arboard` crate)
- Export generated batch to a `.txt` / `.csv` file
- Add a `--check` mode that scores an existing password's strength
