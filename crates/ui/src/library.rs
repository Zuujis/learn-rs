//! The lessons, as they are downloaded: the list of subjects, then each subject in one download that its repository
//! publishes from `main` when a lesson is pushed. Everything is checked by
//! `learn_core` before it is shown, and on a computer a copy is kept so it opens again without a connection.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use eframe::egui;
use learn_core::{
    archive,
    content::{self, Index, Lesson},
    pack,
};

/// Where the lessons are: the `Zuujis` organization's GitHub Pages. Each lesson repository publishes its `main`
/// branch there as one archive, and Pages allows pages from other addresses to read it, which the web version needs.
/// The web page's security policy names this too.
const PUBLISHED: &str = "https://zuujis.github.io";

/// Where lessons come from.
pub enum Source {
    /// A web address.
    Online(String),
    /// A folder of subject folders as their authors write them, read at once. For tests and for trying out new
    /// lessons.
    #[cfg(not(target_arch = "wasm32"))]
    Folder(std::path::PathBuf),
}

impl Source {
    pub fn published() -> Self {
        Self::Online(PUBLISHED.to_owned())
    }
}

enum Load {
    Waiting,
    Failed(String),
}

/// A subject that has arrived, with its lessons in the order its index lists them.
pub struct Shelf {
    pub id: String,
    pub index: Index,
    pub lessons: Vec<Lesson>,
}

/// One download asked for.
#[derive(Clone)]
pub enum Want {
    Subjects,
    Subject(String),
}

impl Want {
    /// How large it may be.
    fn limit(&self) -> usize {
        match self {
            Self::Subjects => content::MAX_BYTES,
            Self::Subject(_) => archive::MAX_ARCHIVE_BYTES,
        }
    }
}

/// What a download turned into.
pub enum Got {
    Subjects(Vec<String>),
    Subject(Index, Vec<Lesson>),
}

/// Reads what was downloaded. A lesson this program cannot read is left out.
fn read(want: &Want, bytes: &[u8]) -> anyhow::Result<Got> {
    match want {
        Want::Subjects => Ok(Got::Subjects(content::parse_subjects(bytes)?)),
        Want::Subject(_) => shelve(archive::unpack(bytes)?),
    }
}

fn shelve(files: archive::Files) -> anyhow::Result<Got> {
    let packed = pack::build(files, false)?;
    Ok(Got::Subject(packed.index, packed.lessons.into_iter().map(|(_, _, lesson)| lesson).collect()))
}

type Inbox = Arc<Mutex<Vec<(Want, Result<Got, String>)>>>;

pub struct Library {
    source: Source,
    ctx: egui::Context,
    inbox: Inbox,
    subjects: Option<Load>,
    /// Subjects not yet in `shelves`, because they are on their way or failed.
    pending: BTreeMap<String, Load>,
    /// In the order the subjects ask for. It only changes while nothing is on its way, so a place in it holds.
    shelves: Vec<Shelf>,
    arrived: Vec<Shelf>,
}

impl Library {
    pub fn new(source: Source, ctx: egui::Context) -> Self {
        let mut library = Self {
            source,
            ctx,
            inbox: Inbox::default(),
            subjects: Some(Load::Waiting),
            pending: BTreeMap::new(),
            shelves: Vec::new(),
            arrived: Vec::new(),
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
        !matches!(self.subjects, Some(Load::Waiting)) && !self.pending.values().any(|i| matches!(i, Load::Waiting))
    }

    /// What went wrong with the subjects, if anything did.
    pub fn trouble(&self) -> Option<&str> {
        if let Some(Load::Failed(why)) = &self.subjects {
            return Some(why);
        }
        self.pending.values().find_map(|i| match i {
            Load::Failed(why) => Some(why.as_str()),
            Load::Waiting => None,
        })
    }

    /// Asks again for the subjects that failed.
    pub fn again(&mut self) {
        if matches!(self.subjects, Some(Load::Failed(_))) {
            self.subjects = Some(Load::Waiting);
            self.fetch(Want::Subjects);
        }
        let failed: Vec<String> =
            self.pending.iter().filter(|(_, i)| matches!(i, Load::Failed(_))).map(|(id, _)| id.clone()).collect();
        for id in failed {
            self.pending.insert(id.clone(), Load::Waiting);
            self.fetch(Want::Subject(id));
        }
    }

    fn fetch(&mut self, want: Want) {
        match &self.source {
            Source::Online(base) => fetch::start(base, want, self.inbox.clone(), self.ctx.clone()),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Folder(folder) => {
                let got = folder::read(folder, &want).map_err(|e| format!("{e:#}"));
                deliver(&self.inbox, want, got);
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
            for (want, got) in arrived {
                self.take(want, got);
            }
        }
        if !self.arrived.is_empty() && self.ready() {
            self.shelves.append(&mut self.arrived);
            self.shelves.sort_by(|a, b| (a.index.order, &a.id).cmp(&(b.index.order, &b.id)));
        }
    }

    fn take(&mut self, want: Want, got: Result<Got, String>) {
        match (want, got) {
            (Want::Subjects, Ok(Got::Subjects(subjects))) => {
                self.subjects = None;
                for id in subjects {
                    self.pending.insert(id.clone(), Load::Waiting);
                    self.fetch(Want::Subject(id));
                }
            }
            (Want::Subjects, Err(why)) => self.subjects = Some(Load::Failed(why)),
            (Want::Subject(id), Ok(Got::Subject(index, lessons))) => {
                self.pending.remove(&id);
                self.arrived.push(Shelf { id, index, lessons });
            }
            (Want::Subject(id), Err(why)) => {
                self.pending.insert(id, Load::Failed(why));
            }
            (Want::Subjects | Want::Subject(_), Ok(_)) => {}
        }
    }
}

fn deliver(inbox: &Inbox, want: Want, got: Result<Got, String>) {
    if let Ok(mut inbox) = inbox.lock() {
        inbox.push((want, got));
    }
}

/// The address of a download: the list of subjects is a file published by the `subjects` repository, and a subject is
/// its repository's archive. Both are what the `main` branch had when its publish workflow last ran.
fn address(base: &str, want: &Want) -> String {
    match want {
        Want::Subjects => format!("{base}/subjects/subjects.toml"),
        Want::Subject(subject) => format!("{base}/{subject}/{subject}.tar.gz"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod folder {
    use std::path::Path;

    use learn_core::{content, pack};

    use super::{Got, Want, shelve};

    /// Each folder inside `folder` that has a `subject.toml` is a subject.
    pub fn read(folder: &Path, want: &Want) -> anyhow::Result<Got> {
        match want {
            Want::Subjects => {
                let mut subjects = Vec::new();
                for entry in std::fs::read_dir(folder)? {
                    let path = entry?.path();
                    if path.join("subject.toml").is_file()
                        && let Some(name) = path.file_name().and_then(|n| n.to_str())
                        && content::plain_id(name)
                    {
                        subjects.push(name.to_owned());
                    }
                }
                anyhow::ensure!(!subjects.is_empty(), "no subjects in {}", folder.display());
                subjects.sort();
                Ok(Got::Subjects(subjects))
            }
            Want::Subject(id) => shelve(pack::files(&folder.join(id))?),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod fetch {
    use std::{path::PathBuf, time::Duration};

    use eframe::egui;

    use super::{Got, Inbox, Want, address, deliver, read};

    fn download(address: &str, limit: usize) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent =
            ureq::Agent::config_builder().https_only(true).timeout_global(Some(Duration::from_secs(30))).build().into();
        let mut response = agent.get(address).call().map_err(|e| e.to_string())?;
        response.body_mut().with_config().limit(limit as u64).read_to_vec().map_err(|e| e.to_string())
    }

    /// The copy kept on this computer.
    fn copy(want: &Want) -> Option<PathBuf> {
        let name = match want {
            Want::Subjects => "subjects.toml".to_owned(),
            Want::Subject(subject) => format!("{subject}.tar.gz"),
        };
        Some(eframe::storage_dir("Zuujis Learn")?.join("lessons").join(name))
    }

    fn keep(copy: Option<&PathBuf>, bytes: &[u8]) {
        // Failing only means there is no copy to fall back on.
        if let Some(copy) = copy
            && let Some(folder) = copy.parent()
            && std::fs::create_dir_all(folder).is_ok()
        {
            let _ = std::fs::write(copy, bytes);
        }
    }

    /// Downloads it so it is current, and uses the copy when that fails.
    fn get(base: &str, want: &Want) -> Result<Got, String> {
        let copy = copy(want);
        let fresh = download(&address(base, want), want.limit())
            .and_then(|bytes| read(want, &bytes).map(|got| (bytes, got)).map_err(|e| format!("{e:#}")));
        match fresh {
            Ok((bytes, got)) => {
                keep(copy.as_ref(), &bytes);
                Ok(got)
            }
            Err(why) => {
                let kept = copy.and_then(|path| std::fs::read(path).ok()).ok_or(why)?;
                read(want, &kept).map_err(|e| format!("{e:#}"))
            }
        }
    }

    pub fn start(base: &str, want: Want, inbox: Inbox, ctx: egui::Context) {
        let base = base.to_owned();
        std::thread::spawn(move || {
            let got = get(&base, &want);
            deliver(&inbox, want, got);
            ctx.request_repaint();
        });
    }
}

#[cfg(target_arch = "wasm32")]
mod fetch {
    use eframe::egui;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    use super::{Inbox, Want, address, deliver, read};

    async fn download(address: String, limit: usize) -> Result<Vec<u8>, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        // Pages lets browsers keep files for minutes; ask the server every time, so a new subject or lesson shows
        // as soon as it is published.
        let init = web_sys::RequestInit::new();
        init.set_cache(web_sys::RequestCache::NoCache);
        let request = window.fetch_with_str_and_init(&address, &init);
        let response: web_sys::Response = JsFuture::from(request).await?.dyn_into()?;
        if !response.ok() {
            return Err(format!("the server answered {}", response.status()).into());
        }
        let buffer = JsFuture::from(response.array_buffer()?).await?;
        let bytes = js_sys::Uint8Array::new(&buffer);
        if bytes.length() as usize > limit {
            return Err("the download is too large".into());
        }
        Ok(bytes.to_vec())
    }

    pub fn start(base: &str, want: Want, inbox: Inbox, ctx: egui::Context) {
        let address = address(base, &want);
        wasm_bindgen_futures::spawn_local(async move {
            let got = download(address, want.limit())
                .await
                .map_err(|e| e.as_string().unwrap_or_else(|| "it could not be downloaded".to_owned()))
                .and_then(|bytes| read(&want, &bytes).map_err(|e| format!("{e:#}")));
            deliver(&inbox, want, got);
            ctx.request_repaint();
        });
    }
}
