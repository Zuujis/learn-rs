# Contributing

Fixes to lessons are as welcome as code. A wrong fact is the most serious kind of bug here.

## Writing a lesson

Lessons are data. No code is needed unless a lesson needs a new kind of question or picture.

- A subject is a folder in `content/` with a `subject.toml` (`title`, `summary`, `order`).
- Every other `.toml` file in that folder is one lesson; its file name is its address.
- A lesson has its sources, the steps it teaches (`[[step]]`, with an optional `figure`) and its `[practice]`.
- Written questions (`generator = "written"`) need a source. Sums, note names and rhythm are computed by the
  generators in `crates/core/src/generate/`.
- Figures are drawn by `crates/core/src/figures.rs`.

The tests refuse an incomplete lesson and say which file is at fault.

## What a lesson must do

- **Work for any age.** Show and play a thing before asking about it. Use short, plain words.
- **Be correct.** Check every fact against the source named in the lesson file, and set `checked` to the day you did.
  A picture that is not to scale says so.
- **Be your own words.** Do not copy text or pictures from a source that does not allow it.

## Sending a change

Run these first; GitHub runs them again on your pull request.

```bash
cargo fmt --all --check
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

By sending a change you agree that code is licensed AGPL-3.0-or-later and lessons CC BY-SA 4.0.
