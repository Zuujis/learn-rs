//! The lessons, as they are downloaded. What a subject or lesson says is checked by `learn_core::content` before
//! anything is shown, and on a computer a copy is kept so it opens again without a connection.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use eframe::egui;
use learn_core::content::{self, FORMAT, Index, Lesson};

/// Where the published lessons are: the files Gitea serves for the `zuujis-learn` organization. Gitea's programming
/// interface is used because it allows pages from other addresses to read the files, which the web version needs.
/// The web page's security policy names this too.
const PUBLISHED: &str = "https://gitea.zuujis.com/api/v1/repos/zuujis-learn";

/// Where lessons come from.
pub enum Source {
    /// A web address.
    Online(String),
    /// A folder laid out as the published site is, read at once. For tests and for trying out new lessons.
    #[cfg(not(target_arch = "wasm32"))]
    Folder(std::path::PathBuf),
}

impl Source {
    pub fn published() -> Self {
        Self::Online(PUBLISHED.to_owned())
    }
}

pub enum Load<T> {
    Waiting,
    Ready(T),
    Failed(String),
}

/// A subject whose list of lessons has arrived.
pub struct Shelf {
    pub id: String,
    pub index: Index,
}

/// One file asked for.
#[derive(Clone)]
pub enum Want {
    Subjects,
    Index(String),
    /// With the checksum its index gives.
    Lesson {
        subject: String,
        lesson: String,
        sha256: String,
    },
}

impl Want {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn path(&self) -> String {
        match self {
            Self::Subjects => "subjects.toml".to_owned(),
            Self::Index(subject) => format!("{subject}/index.toml"),
            Self::Lesson { subject, lesson, .. } => format!("{subject}/{lesson}.toml"),
        }
    }
}

type Inbox = Arc<Mutex<Vec<(Want, Result<Vec<u8>, String>)>>>;

pub struct Library {
    source: Source,
    ctx: egui::Context,
    inbox: Inbox,
    subjects: Load<Vec<String>>,
    /// Lists not yet in `shelves`, because they are on their way or failed.
    indexes: BTreeMap<String, Load<()>>,
    /// In the order the subjects ask for. It only changes while nothing is on its way, so a place in it holds.
    shelves: Vec<Shelf>,
    arrived: Vec<Shelf>,
    lessons: BTreeMap<(String, String), Load<Lesson>>,
}

impl Library {
    pub fn new(source: Source, ctx: egui::Context) -> Self {
        let mut library = Self {
            source,
            ctx,
            inbox: Inbox::default(),
            subjects: Load::Waiting,
            indexes: BTreeMap::new(),
            shelves: Vec::new(),
            arrived: Vec::new(),
            lessons: BTreeMap::new(),
        };
        library.fetch(Want::Subjects);
        library.receive();
        library
    }

    pub fn shelves(&self) -> &[Shelf] {
        &self.shelves
    }

    /// Whether every subject has arrived or failed.
    pub fn ready(&self) -> bool {
        !matches!(self.subjects, Load::Waiting) && !self.indexes.values().any(|i| matches!(i, Load::Waiting))
    }

    /// What went wrong with the subjects, if anything did.
    pub fn trouble(&self) -> Option<&str> {
        if let Load::Failed(why) = &self.subjects {
            return Some(why);
        }
        self.indexes.values().find_map(|i| match i {
            Load::Failed(why) => Some(why.as_str()),
            _ => None,
        })
    }

    /// Asks again for the subjects that failed.
    pub fn again(&mut self) {
        if matches!(self.subjects, Load::Failed(_)) {
            self.subjects = Load::Waiting;
            self.fetch(Want::Subjects);
        }
        let failed: Vec<String> =
            self.indexes.iter().filter(|(_, i)| matches!(i, Load::Failed(_))).map(|(id, _)| id.clone()).collect();
        for id in failed {
            self.indexes.insert(id.clone(), Load::Waiting);
            self.fetch(Want::Index(id));
        }
    }

    pub fn lesson(&self, subject: &str, lesson: &str) -> Option<&Load<Lesson>> {
        self.lessons.get(&(subject.to_owned(), lesson.to_owned()))
    }

    pub fn forget_lesson(&mut self, subject: &str, lesson: &str) {
        self.lessons.remove(&(subject.to_owned(), lesson.to_owned()));
    }

    /// Downloads a lesson unless it is here or on its way.
    pub fn want_lesson(&mut self, subject: &str, lesson: &str) {
        let key = (subject.to_owned(), lesson.to_owned());
        if matches!(self.lessons.get(&key), Some(Load::Ready(_) | Load::Waiting)) {
            return;
        }
        let entry =
            self.shelves.iter().find(|s| s.id == subject).and_then(|s| s.index.lesson.iter().find(|e| e.id == lesson));
        let Some(entry) = entry else { return };
        if entry.format > FORMAT {
            let why = "It needs a newer Zuujis Learn. Please update the app.".to_owned();
            self.lessons.insert(key, Load::Failed(why));
            return;
        }
        let sha256 = entry.sha256.clone();
        self.lessons.insert(key, Load::Waiting);
        self.fetch(Want::Lesson { subject: subject.to_owned(), lesson: lesson.to_owned(), sha256 });
    }

    fn fetch(&mut self, want: Want) {
        match &self.source {
            Source::Online(base) => fetch::start(base, want, self.inbox.clone(), self.ctx.clone()),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Folder(folder) => {
                let read = std::fs::read(folder.join(want.path())).map_err(|e| e.to_string());
                deliver(&self.inbox, want, read);
                self.ctx.request_repaint();
            }
        }
    }

    /// Takes in what has arrived, and asks for what follows from it.
    pub fn receive(&mut self) {
        loop {
            let arrived = self.inbox.lock().map(|mut inbox| std::mem::take(&mut *inbox)).unwrap_or_default();
            if arrived.is_empty() {
                break;
            }
            for (want, bytes) in arrived {
                self.take(want, bytes);
            }
        }
        if !self.arrived.is_empty() && self.ready() {
            self.shelves.append(&mut self.arrived);
            self.shelves.sort_by(|a, b| (a.index.order, &a.id).cmp(&(b.index.order, &b.id)));
        }
    }

    fn take(&mut self, want: Want, bytes: Result<Vec<u8>, String>) {
        fn read<T>(
            bytes: Result<Vec<u8>, String>,
            parse: impl FnOnce(&[u8]) -> anyhow::Result<T>,
        ) -> Result<T, String> {
            parse(&bytes?).map_err(|e| format!("{e:#}"))
        }
        match want {
            Want::Subjects => match read(bytes, content::parse_subjects) {
                Ok(subjects) => {
                    self.subjects = Load::Ready(subjects.clone());
                    for id in subjects {
                        self.indexes.insert(id.clone(), Load::Waiting);
                        self.fetch(Want::Index(id));
                    }
                }
                Err(why) => self.subjects = Load::Failed(why),
            },
            Want::Index(id) => match read(bytes, content::parse_index) {
                Ok(index) => {
                    self.indexes.remove(&id);
                    self.arrived.push(Shelf { id, index });
                }
                Err(why) => {
                    self.indexes.insert(id, Load::Failed(why));
                }
            },
            Want::Lesson { subject, lesson, sha256 } => {
                let loaded = read(bytes, |bytes| {
                    anyhow::ensure!(content::checksum(bytes) == sha256, "the download is not the lesson expected");
                    content::parse_lesson(bytes)
                });
                let loaded = match loaded {
                    Ok(lesson) => Load::Ready(lesson),
                    Err(why) => Load::Failed(why),
                };
                self.lessons.insert((subject, lesson), loaded);
            }
        }
    }
}

fn deliver(inbox: &Inbox, want: Want, bytes: Result<Vec<u8>, String>) {
    if let Ok(mut inbox) = inbox.lock() {
        inbox.push((want, bytes));
    }
}

/// The address of a file. A lesson's carries its checksum, so an old copy kept along the way is not used for it.
/// The list of subjects is a file on the `main` branch of `zuujis-learn.github.io`; each subject's files are on the
/// `gh-pages` branch of its own repository.
fn address(base: &str, want: &Want) -> String {
    match want {
        Want::Subjects => format!("{base}/zuujis-learn.github.io/raw/subjects.toml?ref=main"),
        Want::Index(subject) => format!("{base}/{subject}/raw/index.toml?ref=gh-pages"),
        Want::Lesson { subject, lesson, sha256 } => {
            format!("{base}/{subject}/raw/{lesson}.toml?ref=gh-pages&v={}", sha256.get(..12).unwrap_or_default())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod fetch {
    use std::{path::PathBuf, time::Duration};

    use eframe::egui;
    use learn_core::content::{self, MAX_BYTES};

    use super::{Inbox, Want, address, deliver};

    fn download(address: &str) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent =
            ureq::Agent::config_builder().https_only(true).timeout_global(Some(Duration::from_secs(30))).build().into();
        let mut response = agent.get(address).call().map_err(|e| e.to_string())?;
        response.body_mut().with_config().limit(MAX_BYTES as u64).read_to_vec().map_err(|e| e.to_string())
    }

    /// The copy of a file kept on this computer.
    fn copy(want: &Want) -> Option<PathBuf> {
        Some(eframe::storage_dir("Zuujis Learn")?.join("lessons").join(want.path()))
    }

    fn keep(copy: Option<&PathBuf>, bytes: &[u8]) {
        // Failing only means it is downloaded again next time.
        if let Some(copy) = copy
            && let Some(folder) = copy.parent()
            && std::fs::create_dir_all(folder).is_ok()
        {
            let _ = std::fs::write(copy, bytes);
        }
    }

    /// A lesson whose copy still has the right checksum is not downloaded again. A list is downloaded so it is
    /// current, and the copy is used when that fails.
    fn get(base: &str, want: &Want) -> Result<Vec<u8>, String> {
        let copy = copy(want);
        let kept = || copy.as_ref().and_then(|path| std::fs::read(path).ok());
        if let Want::Lesson { sha256, .. } = want
            && let Some(bytes) = kept()
            && content::checksum(&bytes) == *sha256
        {
            return Ok(bytes);
        }
        match download(&address(base, want)) {
            Ok(bytes) => {
                keep(copy.as_ref(), &bytes);
                Ok(bytes)
            }
            Err(why) => kept().ok_or(why),
        }
    }

    pub fn start(base: &str, want: Want, inbox: Inbox, ctx: egui::Context) {
        let base = base.to_owned();
        std::thread::spawn(move || {
            let bytes = get(&base, &want);
            deliver(&inbox, want, bytes);
            ctx.request_repaint();
        });
    }
}

#[cfg(target_arch = "wasm32")]
mod fetch {
    use eframe::egui;
    use learn_core::content::MAX_BYTES;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    use super::{Inbox, Want, address, deliver};

    async fn download(address: String) -> Result<Vec<u8>, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let response: web_sys::Response = JsFuture::from(window.fetch_with_str(&address)).await?.dyn_into()?;
        if !response.ok() {
            return Err(format!("the server answered {}", response.status()).into());
        }
        let buffer = JsFuture::from(response.array_buffer()?).await?;
        let bytes = js_sys::Uint8Array::new(&buffer);
        if bytes.length() as usize > MAX_BYTES {
            return Err("the file is too large".into());
        }
        Ok(bytes.to_vec())
    }

    pub fn start(base: &str, want: Want, inbox: Inbox, ctx: egui::Context) {
        let address = address(base, &want);
        wasm_bindgen_futures::spawn_local(async move {
            let bytes = download(address)
                .await
                .map_err(|e| e.as_string().unwrap_or_else(|| "it could not be downloaded".to_owned()));
            deliver(&inbox, want, bytes);
            ctx.request_repaint();
        });
    }
}
