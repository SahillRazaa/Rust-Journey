# P01: Guessing game, production grade

The Rust Book's chapter 2 builds a toy guessing game. You will build it once exactly as the Book
does, typed by hand, then turn it into something you would let a user touch.

## Step 0: create the crate

```bash
cd projects/p01-guessing-game
cargo init --name guess      # creates src/main.rs + Cargo.toml in this folder
cargo add rand
```

`cargo init` registers the crate in the root workspace for you; open the root `Cargo.toml` to
see the line it added. Then add this to the crate's own Cargo.toml so it follows the house lint rules:

```toml
[lints]
workspace = true
```

## Step 1: the Book version
Follow https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html. Type it, run it, commit it.
Note: `rand` may be newer than the Book's version. If a function name does not exist, open
https://docs.rs/rand and find the current one. Reading docs.rs is a core Rust skill.

## Step 2: requirements

1. **Difficulty flag.** `guess --difficulty easy|normal|hard` sets the range and attempt limit:
   easy 1 to 50 with 10 attempts, normal 1 to 100 with 7, hard 1 to 1000 with 10.
   Default is normal. Parse arguments yourself with `std::env::args()` (no `clap` yet; that comes in P02).
2. **Seed flag.** `--seed 42` makes the secret number reproducible (use a seeded RNG from `rand`).
   Without it, the secret is random.
3. **Bad CLI arguments** print a usage message to stderr and exit with code 2.
4. **Bad guesses never panic and never cost an attempt:** text, empty line, negative numbers,
   numbers out of range, numbers too big for the type. Each gets a specific, friendly message.
5. **End of input** (Ctrl-D, or a closed pipe) exits cleanly with a goodbye message.
   Hint: `read_line` returns `Ok(0)` at end of input.
6. **Attempts left** are shown after every guess. Running out reveals the number.
7. **Play again?** After each round ask y/n. Keep the best score (fewest guesses) for the session.

## Step 3: architecture (this is the real lesson)
Keep the logic pure and the I/O at the edges, the same way you keep a ViewModel free of Android framework code.

- `fn evaluate(secret: u32, guess: u32) -> Feedback` where `Feedback` is your own enum
  (`TooLow`, `TooHigh`, `Correct`). Use `match` on `guess.cmp(&secret)`.
- `fn parse_guess(input: &str, min: u32, max: u32) -> Result<u32, GuessError>` where `GuessError`
  is your own enum (`Empty`, `NotANumber`, `OutOfRange { min, max }`, ...).
- `main` only reads input, calls these functions and prints.

## Step 4: tests
- At least 10 unit tests covering `evaluate` and `parse_guess`, including every `GuessError` variant.
- No test may read stdin.
- Bonus: pipe input to the binary to test a full game:
  `printf "50\n25\n37\n" | cargo run -p guess -- --seed 7`

## Done means
- `bash scripts/check.sh` is green (fmt, clippy with warnings as errors, tests)
- Zero `unwrap()`/`expect()` outside tests, unless a comment proves it cannot fail
- README.md in this folder: what it is, how to run it, one thing you would improve
- Pushed to GitHub with CI green

Send me the repo link when done. I will review it like a pull request.
