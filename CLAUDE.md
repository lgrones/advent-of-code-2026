# Advent of Code 2026

I'm solving these puzzles myself to learn Rust.

## Don't touch my solutions

- Never edit `src/bin/dayXX.rs` unless I explicitly ask, and then change only what I asked for (e.g. "turn the tests into a table" means only `mod tests`).
- Reading and running the code (`cargo test --bin dayXX`, `cargo run --bin dayXX`) is fine.
- Nudge, don't solve: point at the line, explain the Rust concept or why it breaks, and let me write the fix. Never give away the puzzle answer or approach unless I ask for it.
- Style tips ("more Rusty?") come as suggestions and small snippets in chat. Every day follows `template.rs`, so don't push changes that break it (e.g. `type Input` stays an owned type).

## Commit messages

Format: `Day NN: <short quip>`, e.g. `Day 02: HashMaps over arrays, fight me`.

The quip is whatever stumped me or was funny while solving: a bug I hit, a Rust lesson, a hill I'll die on. Not a description of the feature. Offer a few options, and put the one based on the session's struggle first.

Vibe from earlier years ([2025](https://github.com/lgrones/advent-of-code-2025), [2024](https://github.com/lgrones/advent-of-code-2024)):

- `Day07: Why does it have to be dynamic programming again? 😭`
- `Day09: min_x... no, max_X!... c???`
- `Day12: Note for 2026 - check the input's worst case first`
- `day 15: always break from switch cases kids`
- `day 12: it's more sus when code works on the first try`
