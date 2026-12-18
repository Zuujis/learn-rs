# Zuujis Learn

Short lessons in many subjects, for any age. Each lesson shows and plays a thing first, then lets you practise it.
No account, no ads, no timers, no penalties, and a missed question comes back. Subjects so far: music, math,
science.

The web version is at [learn.zuujis.com](https://learn.zuujis.com). The same program runs on macOS, Windows and
Linux.

The lessons are not built into the program. Each subject is its own repository in
[zuujis-learn](https://gitea.zuujis.com/zuujis-learn), and the program downloads each subject, with all its lessons, when it opens.

## Where it runs

| System | Processors |
| --- | --- |
| Web (also how phones and tablets use it) | any current browser with WebAssembly |
| macOS 11 or newer | Apple Silicon and Intel |
| Windows | x86_64 and ARM64 |
| Linux | x86_64 and ARM64 |

There are no native Android or iOS apps. Downloads will be on the
[releases page](https://gitea.zuujis.com/zuujis-learn/learn-rs/releases).

### Opening a downloaded app

We do not pay for developer certificates, so the downloads are not notarised or signed by a company.

- **macOS:** the first time, open it, then go to System Settings > Privacy & Security and choose "Open Anyway".
- **Windows:** SmartScreen may warn you; choose "More info", then "Run anyway".

Each release lists a SHA-256 checksum for every file in `SHA256SUMS`. If you would rather not trust a download,
build it yourself.

## Building

You need [Rust](https://rustup.rs); the version and targets are in `rust-toolchain.toml`. On Linux, also install
the ALSA headers (`libasound2-dev` on Debian and Ubuntu).

```bash
cargo run --release -p learn
```

```bash
cargo test
```

Downloads are packaged by the scripts Zuujis apps share
([zuujis-build](https://gitea.zuujis.com/zuujis-open/zuujis-build)). On a Mac, this makes `Zuujis Learn.app` as a
`.zip` and a `.dmg` in `dist` (use `macos-x86_64` on an Intel Mac):

```bash
packaging/build-tools.sh package.sh macos-arm64 dist
```

It signs with your own free Apple
Development certificate if you have one (any Apple ID can make one in Xcode), or ad hoc if not. Set `CODESIGN_ID`
to pick a certificate.

For the web:

```bash
cargo install --locked wasm-bindgen-cli --version 0.2.129
```

```bash
packaging/web/package.sh
```

That makes `dist/web`, a folder any static web server can serve. The app's WebAssembly is gzipped and split into
parts that are fetched at once and joined by a small loader. `packaging/web/_headers` lists the headers to send.
If `wasm-opt` is installed, the script also uses it to make the app smaller.

## Layout

- `crates/core/`: reads lessons, makes questions, draws figures, makes sounds. No screen code.
- `crates/ui/`: downloads the lessons and draws the screens, shared by every version.
- `apps/`: the desktop app, the web app, the web loader, and `learn-pack`, which checks and publishes a subject.
- `fixtures/`: copies of a few lessons, for the tests.

To add or fix a lesson, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Privacy

There are no accounts, ads or analytics, and nothing about you is sent. The program downloads the lessons from
gitea.zuujis.com, which sees those requests as it would for any web page. Best scores are kept on your device. Copies
of downloaded lessons are kept by the desktop programs, so the lessons also open without a connection.

## Licence

The program is [AGPL-3.0-or-later](LICENSE). The lessons are CC BY-SA 4.0; each subject repository has the licence
file. See also [CREDITS.md](CREDITS.md).
