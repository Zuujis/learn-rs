# Contributing

Fixes to lessons are as welcome as code. A wrong fact is the most serious kind of bug here.

## Writing a lesson

Lessons are data. No code is needed unless a lesson needs a new kind of question or picture.

- Each subject is a repository in [zuujis-learn](https://gitea.zuujis.com/zuujis-learn). Send lesson changes there.
- A subject has a `subject.toml` (`title`, `summary`, `order`) and one file per lesson in `lessons/`; a lesson's file
  name is its address.
- A lesson has its sources, the steps it teaches (`[[step]]`) and its `[practice]`.
- A step has a `title`, `text` and an optional `figure`. `kind = "example"` shows it as a worked example and
  `kind = "fact"` as "Did you know?". A `[step.check]` is a question to try on the spot; it is not scored.
- Written questions (`generator = "written"`, `[[practice.question]]`, and every `[step.check]`) need a source.
  Sums, note names and rhythm are computed by the generators in `crates/core/src/generate/`.
- A written question has a `prompt`, a `why` shown after it is answered, an optional `figure`, and a `kind`:
  - `"choice"` (the default): the `answer` and 1 to 5 `wrong` ones, shown shuffled.
  - `"type"`: the `answer` is typed. Case, spacing, a full stop at the end and commas in numbers do not matter, and
    `0.5` is `.5`. List other right spellings in `accept`.
  - `"order"`: `items` in their right order (2 to 8); they are shown shuffled and tapped in order.
- Figures are drawn by `crates/core/src/figures.rs`: `sum:3+4`, `take:7-2`, `array:3x4`, `clock:3:15`,
  `fraction:3/4`, `numberline:0..10@7` (the `@7` rings 7), `treble:28`, `note:2`, `rest:4` and `planets`.

To check a subject before sending it, from this repository:

```bash
cargo run --release -p learn-pack -- ../music ../music-packed
```

It refuses an incomplete lesson and says which file is at fault. To see the lessons in the app first, open the folder
that holds your subject folders:

```bash
cargo run -p learn -- --lessons ..
```

There is no publishing step: the app reads each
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
