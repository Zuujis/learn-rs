# Contributing

Fixes to lessons are as welcome as code. A wrong fact is the most serious kind of bug here.

## Writing a lesson

Lessons are data. No code is needed unless a lesson needs a new kind of question or picture.

- Each subject is a repository in [zuujis-learn](https://gitea.zuujis.com/zuujis-learn). Send lesson changes there.
- A subject has a `subject.toml` (`title`, `summary`, `order`) and one file per lesson in `lessons/`; a lesson's file
  name is its address.
- A lesson has its sources, the steps it teaches (`[[step]]`, with an optional `figure`) and its `[practice]`.
- Written questions (`generator = "written"`) need a source. Sums, note names and rhythm are computed by the
  generators in `crates/core/src/generate/`.
- Figures are drawn by `crates/core/src/figures.rs`.

To check a subject before sending it, from this repository:

```bash
cargo run --release -p learn-pack -- ../music ../music-packed
```

It refuses an incomplete lesson and says which file is at fault. There is no publishing step: the app reads each
subject from its `main` branch, so a lesson pushed there shows the next time the app is opened. Check it first.

A new subject also needs its name added to `subjects.toml` in
[subjects](https://gitea.zuujis.com/zuujis-learn/subjects). A new kind of question or picture
needs a new version of the app first: raise `FORMAT` in `crates/core/src/content.rs`. Older apps cannot read such a lesson
and leave it out, so release the new app before pushing the lesson.

## What a lesson must do

- **Work for any age.** Show and play a thing before asking about it. Use short, plain words.
- **Be correct.** Check every fact against the source named in the lesson file, and set `checked` to the day you did.
  A picture that is not to scale says so.
- **Be your own words.** Do not copy text or pictures from a source that does not allow it.

## Sending a change

Run these first; Gitea runs them again on your pull request.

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
