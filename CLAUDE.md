# learn.zuujis.com

Zuujis Learn is the place for teaching, in many subjects (owner, 2026-12-14: "music should be the place to make
music. learn should be teaching stuff"; "we need to teach a lot of different subjects so prepare for that. we want
this to be really good"). Making music stays on music.zuujis.com. Repo: `zuujis-learn/learn-rs`. Open source and public on Gitea (gitea.zuujis.com):
**keep server names, hosts and paths on our boxes out of every file here.**

It is an egui app like the Craft apps (macOS, Windows, Linux and web), not a server: the web version is a static
folder. Gitea is its home (gitea.zuujis.com/zuujis-learn/learn-rs); `.gitea/workflows/check.yml` checks it; no third-party actions. A `v<version>`
tag runs `release.yml` (Linux and web, into a draft release); `packaging/publish.sh <tag>` on a Mac adds the Mac
downloads and publishes. There is no Windows builder yet. Packaging scripts live in `packaging/tools` (folded in from zuujis-build, 2026-12-20): Learn
describes itself in `packaging/app.conf`, and `packaging/build-tools.sh` runs them; change formats there.

- **For any age:** show and play a thing before asking about it, short plain words, large notation and buttons, no
  timers or penalties, missed questions come back, nothing needs an account.
- **Teach only what is correct.** Check every written fact against the source named in the lesson file, and set
  `checked` to the day you did. A picture that is not to scale says so.
- Lessons are not in this repo (owner, 2026-12-14). Each subject is a public repo in the `Zuujis` org on GitHub
  (`subject.toml`, `lessons/<id>.toml`). Its `publish` workflow puts an archive of `main` on GitHub Pages
  (`https://zuujis.github.io/<subject>/<subject>.tar.gz`; Pages sends the CORS header the web version needs, GitHub's own
  archive download does not); the repo `subjects` publishes `subjects.toml` the same way. The app downloads each subject as one archive when opened, checks every file
  (`learn_core::archive`, `pack::build`) and leaves out a lesson it cannot read.
  `fixtures/` holds test copies only. Keep lessons as data; add code only for a new generator or figure, and raise
  `content::FORMAT` when older apps could not show a lesson.
- Best scores stay on the device. The program only downloads lessons; it sends nothing about the person. A new
  address it downloads from must also be in the page's CSP (`packaging/web/index.html`).
- A window of the zuujis.com desktop is about 560x640: keep a question, its answers and its feedback visible.
- No paid developer accounts (Apple, Google, Microsoft). Mac builds sign with the person's own certificate, or ad
  hoc; on the owner's Mac that is `CODESIGN_ID`.
- Checks: `../scripts/site check learn.zuujis.com`, plus `cargo fmt --all --check`. That does not lint the web code:
  also run clippy for `wasm32-unknown-unknown` on `learn-web` and `learn-web-boot`. Web and Mac builds compile too:
  hold a build-queue ticket (`site queue`). Mute sound before testing playback in a browser.
- The browser's phone emulation reports the canvas size wrongly (text looks twice as big); test at a width of 768
  or more, or delete `ResizeObserverEntry.prototype.devicePixelContentBoxSize` in a copy of `start.js`.

v0.0.1a is the current version (2026-12-14; `0.0.1-a` in `Cargo.toml`, tag `v0.0.1a`) and the web version is live at
https://learn.zuujis.com. The live copy is updated by rebuilding and copying the web folder; a release does not
update it. `package.sh` adds a build id to the addresses of the scripts and style, because browsers keep those for
days; any new file the page loads under a fixed name needs the same. Test an update in a browser that had the old one.

Not yet done: hub registration (`learn` in site-kit `desktop.rs` APPS, open access, allow `autoplay`, no panels,
icon from `web/icon-512.png`). It needs the owner's go-ahead. The music lessons still on music.zuujis.com come out
after that.
