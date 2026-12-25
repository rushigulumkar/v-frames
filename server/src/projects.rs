//! Looking after projects: another name, the deleted ones that can still come back, and earlier
//! versions to go back to.
//!
//! One project is a few files with the same name: the project, its notes, its chat and a folder of
//! earlier versions. They move together or not at all.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use filmcraft_engine::Session;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::{Engine, clean_name, name_of, project_path, save_if_needed, state};
use crate::error::{AppError, Result};
use crate::files;
use crate::notes::Notes;

/// The newest versions are all kept. Of older ones, only the last of each day.
const NEWEST: usize = 20;
const DAYS: usize = 30;
const DAY: u64 = 24 * 60 * 60;

/// What a deleted project was called, and when it was deleted.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Deleted {
    name: String,
    deleted: u64,
}

/// One earlier version, newest first in every list. Its id is the second it was kept in.
#[derive(Clone, Debug, Serialize)]
pub struct Version {
    pub id: u64,
    #[serde(flatten)]
    pub label: Label,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Label {
    /// What came after it, such as the message that was sent, or the name the person gave it.
    pub why: String,
    /// The person named it, so it stays until they delete the project.
    pub named: bool,
}

impl Engine {
    pub fn project_file(&self, name: &str) -> PathBuf {
        self.folders.projects.join(format!("{name}.fcproj"))
    }

    fn versions_folder(&self, name: &str) -> PathBuf {
        self.folders.data.join("versions").join(name)
    }

    fn deleted_folder(&self) -> PathBuf {
        self.folders.data.join("deleted")
    }

    /// Everything that belongs to a project, each with its name in the folder of a deleted one.
    fn parts(&self, name: &str) -> [(PathBuf, &'static str); 4] {
        let file = self.project_file(name);
        [
            (Notes::path(&file), "notes.json"),
            (self.folders.agent.join(format!("{name}.json")), "chat.json"),
            (self.versions_folder(name), "versions"),
            (file, "project.fcproj"),
        ]
    }

    /// The project with this name, as the folder of projects has it. What was asked for never
    /// becomes part of a path itself.
    fn known(&self, name: &str) -> Result<String> {
        let wanted = clean_name(name);
        self.projects()?.into_iter().find(|p| Some(p) == wanted.as_ref()).ok_or_else(|| AppError::not_found(format!("There is no project called {name}")))
    }

    /// The folder of a deleted project that can still come back.
    fn deleted(&self, id: u64) -> Result<PathBuf> {
        let folder = self.deleted_folder();
        let found = numbers(&folder, "").into_iter().find(|n| *n == id).map(|n| folder.join(n.to_string()));
        found.filter(|f| f.join("about.json").is_file()).ok_or_else(|| AppError::not_found("This project was already deleted for good"))
    }

    /// A name no project has yet, on every system: Windows and Mac see no difference between
    /// `Reel` and `reel`.
    fn free_name(&self, wanted: &str) -> Result<String> {
        let taken: Vec<String> = self.projects()?.iter().map(|p| p.to_lowercase()).collect();
        let free = |name: &String| !taken.contains(&name.to_lowercase()) && self.parts(name).iter().all(|(path, _)| !path.exists());
        Ok(std::iter::once(wanted.to_string()).chain((2..).map(|n| format!("{wanted} {n}"))).find(free).unwrap_or_default())
    }

    /// Give a project another name. An open one stays open, with its undo steps.
    pub async fn rename_project(self: &Arc<Self>, name: &str, to: &str) -> Result<(String, String)> {
        let old = self.known(name)?;
        let new = clean_name(to).ok_or_else(|| AppError::bad("Give the project a name"))?;
        if new == old {
            return Ok((old, new));
        }
        let taken = new.to_lowercase() != old.to_lowercase() && self.projects()?.iter().any(|p| p.to_lowercase() == new.to_lowercase());
        if taken {
            return Err(AppError::bad(format!("There is already a project called {new}")));
        }
        let engine = self.clone();
        let names = (old.clone(), new.clone());
        self.with(move |s| {
            let open = is_open(s, &old);
            if open {
                save_if_needed(s)?;
            }
            let moves: Vec<_> = engine.parts(&old).into_iter().zip(engine.parts(&new)).map(|((from, _), (to, _))| (from, to)).collect();
            move_all(&moves)?;
            if open && let Err(e) = s.execute("file.saveAs", json!({"path": engine.project_file(&new).to_string_lossy()})) {
                let back: Vec<_> = moves.into_iter().map(|(from, to)| (to, from)).collect();
                move_all(&back)?;
                return Err(e.into());
            }
            if open {
                engine.remember_open(&new);
            }
            Ok(())
        })
        .await?;
        crate::scores::renamed(&self.folders.data, &names.0, &names.1)?;
        self.taste.renamed(&names.0, &names.1);
        self.announce(json!({"type": "projects"}));
        Ok(names)
    }

    /// Put a project away. It can come back until it is deleted for good. The files it used stay
    /// where they are, because another project may use them too.
    pub async fn delete_project(self: &Arc<Self>, name: &str) -> Result<String> {
        let name = self.known(name)?;
        let engine = self.clone();
        let gone = name.clone();
        self.with(move |s| {
            if is_open(s, &name) {
                save_if_needed(s)?;
                s.execute("file.closeProject", json!({"force": true}))?;
                engine.forget_open();
            }
            let now = now();
            let folder = (now..).map(|n| engine.deleted_folder().join(n.to_string())).find(|f| !f.exists()).unwrap_or_default();
            std::fs::create_dir_all(&folder)?;
            files::save(&folder.join("about.json"), &Deleted { name: name.clone(), deleted: now })?;
            let moves: Vec<_> = engine.parts(&name).into_iter().map(|(from, part)| (from, folder.join(part))).collect();
            move_all(&moves).inspect_err(|_| drop(std::fs::remove_dir_all(&folder)))
        })
        .await?;
        self.announce(json!({"type": "projects"}));
        Ok(gone)
    }

    /// The projects that can still come back, newest first.
    pub fn deleted_projects(&self) -> Value {
        let mut found: Vec<(u64, Deleted)> = numbers(&self.deleted_folder(), "")
            .into_iter()
            .filter_map(|id| Some((id, files::read(&self.deleted_folder().join(id.to_string()).join("about.json"))?)))
            .collect();
        found.sort_by_key(|(id, _)| std::cmp::Reverse(*id));
        json!(found.into_iter().map(|(id, about)| json!({"id": id, "name": about.name, "deleted": about.deleted})).collect::<Vec<_>>())
    }

    pub async fn bring_back(self: &Arc<Self>, id: u64) -> Result<String> {
        let folder = self.deleted(id)?;
        let about: Deleted = files::read(&folder.join("about.json")).ok_or_else(|| AppError::not_found("This project was already deleted for good"))?;
        let name = self.free_name(&clean_name(&about.name).unwrap_or_else(|| "Project".into()))?;
        let engine = self.clone();
        let back = name.clone();
        self.with(move |_| {
            let moves: Vec<_> = engine.parts(&name).into_iter().map(|(to, part)| (folder.join(part), to)).collect();
            move_all(&moves)?;
            Ok(std::fs::remove_dir_all(&folder)?)
        })
        .await?;
        self.announce(json!({"type": "projects"}));
        Ok(back)
    }

    pub fn delete_for_good(&self, id: u64) -> Result<()> {
        Ok(std::fs::remove_dir_all(self.deleted(id)?)?)
    }

    // ---- earlier versions ----

    /// Keep the project as it is on disk now, unless it is the same as the newest version.
    pub fn keep_version(&self, name: &str, why: &str) -> Result<()> {
        self.keep(name, why, false)
    }

    fn keep(&self, name: &str, why: &str, named: bool) -> Result<()> {
        let (file, folder) = (self.project_file(name), self.versions_folder(name));
        let bytes = match std::fs::read(&file) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        let known = numbers(&folder, ".fcproj");
        let newest = known.iter().max();
        let label = Label { why: why.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect(), named };
        let same = newest.filter(|id| std::fs::read(folder.join(format!("{id}.fcproj"))).is_ok_and(|old| old == bytes));
        if let Some(id) = same {
            return if named { files::save(&folder.join(format!("{id}.json")), &label) } else { Ok(()) };
        }
        std::fs::create_dir_all(&folder)?;
        let id = now().max(newest.map_or(0, |id| id + 1));
        files::save(&folder.join(format!("{id}.json")), &label)?;
        if let Ok(notes) = std::fs::read(Notes::path(&file)) {
            files::replace(&folder.join(format!("{id}.notes.json")), &notes)?;
        }
        // the project comes last: a version counts only once it is there
        files::replace(&folder.join(format!("{id}.fcproj")), &bytes)?;
        let may_go = known.into_iter().chain([id]).filter(|id| !label_of(&folder, *id).named);
        for old in too_many(may_go.collect()) {
            for ending in ["fcproj", "notes.json", "json"] {
                let _ = std::fs::remove_file(folder.join(format!("{old}.{ending}")));
            }
        }
        Ok(())
    }

    /// Keep a version of the open project before something big happens to it.
    pub async fn keep_open_version(self: &Arc<Self>, why: String) -> Result<()> {
        let engine = self.clone();
        self.with(move |s| {
            save_if_needed(s)?;
            engine.keep_version(&name_of(&project_path(s)?), &why)
        })
        .await
    }

    /// Keep how the open project is now under a name the person chose, such as `Cut approved`.
    pub async fn name_version(self: &Arc<Self>, label: &str) -> Result<()> {
        let label = label.trim().to_string();
        if label.is_empty() {
            return Err(AppError::bad("Give this version a name"));
        }
        let engine = self.clone();
        self.with(move |s| {
            save_if_needed(s)?;
            engine.keep(&name_of(&project_path(s)?), &label, true)
        })
        .await
    }

    pub fn versions(&self, name: &str) -> Result<Vec<Version>> {
        let folder = self.versions_folder(&self.known(name)?);
        let mut ids = numbers(&folder, ".fcproj");
        ids.sort_unstable_by_key(|id| std::cmp::Reverse(*id));
        Ok(ids.into_iter().map(|id| Version { id, label: label_of(&folder, id) }).collect())
    }

    /// The file of one version.
    pub fn version_file(&self, name: &str, id: u64) -> Result<PathBuf> {
        let folder = self.versions_folder(&self.known(name)?);
        numbers(&folder, ".fcproj").into_iter().find(|n| *n == id).map(|n| folder.join(format!("{n}.fcproj"))).ok_or_else(|| AppError::not_found("This version is not there any more"))
    }

    /// Go back to an earlier version and open it. What is there now is kept as a version first, so
    /// this can be taken back too.
    pub async fn go_back(self: &Arc<Self>, name: &str, id: u64) -> Result<Value> {
        let name = self.known(name)?;
        let kept = self.version_file(&name, id)?;
        let bytes = std::fs::read(&kept)?;
        let notes = std::fs::read(kept.with_extension("notes.json")).ok();
        let engine = self.clone();
        let opened = self
            .with(move |s| {
                save_if_needed(s)?;
                engine.keep_version(&name, "Going back to an earlier version")?;
                let file = engine.project_file(&name);
                let before = (std::fs::read(&file)?, std::fs::read(Notes::path(&file)).ok());
                put(&file, &bytes, notes.as_deref())?;
                if let Err(e) = s.execute("file.open", json!({"path": file.to_string_lossy()})) {
                    put(&file, &before.0, before.1.as_deref())?;
                    return Err(AppError::bad(format!("This version can't be opened, so nothing was changed: {e}")));
                }
                engine.remember_open(&name);
                state(s)
            })
            .await?;
        self.announce(json!({"type": "reload"}));
        Ok(opened)
    }

    /// Open a project. If v-frames stopped before its last changes were saved, they come back.
    pub fn open_file(&self, s: &mut Session, name: &str) -> Result<()> {
        let file = self.project_file(name);
        let changed = file.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let unsaved = s.execute("file.recoveryList", json!({}))?;
        for lost in unsaved.as_array().into_iter().flatten().filter(|c| c["projectPath"].as_str().is_some_and(|p| Path::new(p) == file)) {
            let id = json!({"id": lost["id"]});
            if lost["savedUnix"].as_u64().unwrap_or(0) < changed {
                let _ = s.execute("file.discardRecovery", id);
                continue;
            }
            self.keep_version(name, "Bringing back unsaved changes")?;
            match s.execute("file.recover", id).and_then(|_| s.execute("file.save", json!({}))) {
                Ok(_) => return Ok(()),
                Err(e) => eprintln!("Unsaved changes to {name} could not be brought back: {e}"),
            }
        }
        s.execute("file.open", json!({"path": file.to_string_lossy()})).map_err(|e| {
            let help = if numbers(&self.versions_folder(name), ".fcproj").is_empty() { "" } else { " Choose “Earlier versions” beside it in the list of projects to go back to one that works." };
            AppError::bad(format!("{name} can't be opened: {e}.{help}"))
        })?;
        Ok(())
    }
}

fn put(file: &Path, project: &[u8], notes: Option<&[u8]>) -> Result<()> {
    files::replace(file, project)?;
    match notes {
        Some(notes) => files::replace(&Notes::path(file), notes),
        None => match std::fs::remove_file(Notes::path(file)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        },
    }
}

fn is_open(s: &Session, name: &str) -> bool {
    project_path(s).is_ok_and(|p| name_of(&p) == name)
}

/// Move every file that is there. If one can't be moved, all go back.
fn move_all(moves: &[(PathBuf, PathBuf)]) -> Result<()> {
    let mut done: Vec<&(PathBuf, PathBuf)> = Vec::new();
    for pair in moves.iter().filter(|(from, _)| from.exists()) {
        let (from, to) = pair;
        let moved = to.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::rename(from, to));
        if let Err(e) = moved {
            for (from, to) in done {
                let _ = std::fs::rename(to, from);
            }
            return Err(AppError::internal(format!("{} could not be moved, so nothing was changed: {e}", from.display())));
        }
        done.push(pair);
    }
    Ok(())
}

fn label_of(folder: &Path, id: u64) -> Label {
    files::read(&folder.join(format!("{id}.json"))).unwrap_or_default()
}

/// The numbers that files or folders with this ending are named after.
fn numbers(folder: &Path, ending: &str) -> Vec<u64> {
    let names = std::fs::read_dir(folder).into_iter().flatten().filter_map(|e| e.ok()?.file_name().into_string().ok());
    names.filter_map(|name| name.strip_suffix(ending)?.parse().ok()).collect()
}

/// Which versions can go.
fn too_many(mut ids: Vec<u64>) -> Vec<u64> {
    ids.sort_unstable_by_key(|id| std::cmp::Reverse(*id));
    let older = ids.split_off(ids.len().min(NEWEST));
    let mut days = Vec::new();
    older
        .into_iter()
        .filter(|id| {
            let day = id / DAY;
            let last_of_day = !days.contains(&day);
            if last_of_day {
                days.push(day);
            }
            !last_of_day || days.len() > DAYS
        })
        .collect()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::NewProject;
    use crate::notes::Finding;

    async fn engine(test: &str) -> (Arc<Engine>, PathBuf) {
        let data = std::env::temp_dir().join(format!("vframes-{test}-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        create(&engine, "Reel").await;
        (engine, data)
    }

    async fn create(engine: &Arc<Engine>, name: &str) {
        engine.new_project(NewProject { name: name.into(), width: 1080, height: 1920, fps: 30.0 }).await.unwrap();
    }

    async fn write(engine: &Arc<Engine>, text: &'static str) {
        engine.with(move |s| Ok(s.execute("graphics.newText", json!({"text": text, "seconds": 2, "newClip": true}))?)).await.unwrap();
    }

    async fn clips(engine: &Arc<Engine>) -> usize {
        engine.with(|s| Ok(crate::engine::clips(s).len())).await.unwrap()
    }

    #[tokio::test]
    async fn a_new_name_takes_everything_along() {
        let (engine, data) = engine("rename").await;
        write(&engine, "One").await;
        engine.change_notes(|n| n.remember(Finding { item: None, second: None, size: None, text: "Keep it calm".into() })).await.unwrap();
        std::fs::write(data.join("agent/Reel.json"), "{}").unwrap();
        engine.keep_open_version("First".into()).await.unwrap();
        crate::scores::score(&data, serde_json::from_value(json!({"project": "Reel", "stars": 4})).unwrap()).unwrap();
        create(&engine, "Other").await;
        assert!(engine.rename_project("Reel", "other").await.is_err(), "it would have replaced another project");
        engine.open_project("Reel".into()).await.unwrap();
        engine.rename_project("Reel", "Summer: film").await.unwrap();
        assert_eq!(engine.project_name().await.unwrap(), "Summer film");
        assert_eq!(engine.state().await.unwrap()["project"]["name"], "Summer film");
        assert_eq!(engine.notes().await.unwrap().findings.len(), 1);
        assert_eq!((clips(&engine).await, engine.versions("Summer film").unwrap().len()), (1, 1));
        assert!(data.join("agent/Summer film.json").exists() && !data.join("projects/Reel.fcproj").exists());
        assert_eq!(crate::scores::scores(&data)[0].project, "Summer film");
        // the same name in other letters, and a project that is not open
        engine.rename_project("Summer film", "summer film").await.unwrap();
        engine.rename_project("Other", "Another").await.unwrap();
        engine.open_project("Another".into()).await.unwrap();
        assert_eq!(engine.state().await.unwrap()["project"]["name"], "Another");
        let mut names = engine.projects().unwrap();
        names.sort();
        assert_eq!(names, ["Another", "summer film"]);
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[tokio::test]
    async fn a_deleted_project_can_come_back() {
        let (engine, data) = engine("delete").await;
        write(&engine, "One").await;
        engine.delete_project("Reel").await.unwrap();
        assert!(engine.projects().unwrap().is_empty() && engine.project_name().await.is_err());
        assert!(engine.state().await.unwrap()["sequence"].is_null());
        // a new project took the name meanwhile
        create(&engine, "Reel").await;
        let id = engine.deleted_projects()[0]["id"].as_u64().unwrap();
        assert_eq!(engine.bring_back(id).await.unwrap(), "Reel 2");
        assert_eq!(engine.deleted_projects(), json!([]));
        engine.open_project("Reel 2".into()).await.unwrap();
        assert_eq!(clips(&engine).await, 1);
        engine.delete_project("Reel 2").await.unwrap();
        let id = engine.deleted_projects()[0]["id"].as_u64().unwrap();
        engine.delete_for_good(id).unwrap();
        assert!(engine.delete_for_good(id).is_err() && engine.bring_back(id).await.is_err());
        for outside in ["../projects/Reel", "..", "/Reel/../x", ""] {
            assert!(engine.delete_project(outside).await.is_err() && engine.versions(outside).is_err() && engine.go_back(outside, 1).await.is_err(), "{outside}");
        }
        assert_eq!(engine.projects().unwrap(), ["Reel"]);
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[tokio::test]
    async fn earlier_versions_open_and_can_be_left_again() {
        let (engine, data) = engine("versions").await;
        write(&engine, "One").await;
        engine.keep_open_version("Make it\n  faster".into()).await.unwrap();
        engine.keep_open_version("Nothing changed".into()).await.unwrap();
        assert_eq!(engine.versions("Reel").unwrap().iter().map(|v| v.label.why.as_str()).collect::<Vec<_>>(), ["Make it faster"]);
        engine.name_version("Cut approved").await.unwrap();
        let named = &engine.versions("Reel").unwrap()[0].label;
        assert!(named.named && named.why == "Cut approved" && engine.name_version(" ").await.is_err());
        write(&engine, "Two").await;
        let first = engine.versions("Reel").unwrap()[0].id;
        engine.go_back("Reel", first).await.unwrap();
        assert_eq!(clips(&engine).await, 1);
        let later = engine.versions("Reel").unwrap()[0].id;
        engine.go_back("Reel", later).await.unwrap();
        assert_eq!(clips(&engine).await, 2);
        assert!(engine.go_back("Reel", 1).await.is_err());
        // a damaged project says how to go on, and a damaged version changes nothing
        create(&engine, "Other").await;
        std::fs::write(engine.project_file("Reel"), "not a project").unwrap();
        assert!(engine.open_project("Reel".into()).await.unwrap_err().message.contains("Earlier versions"));
        let broken = engine.versions_folder("Reel").join("5.fcproj");
        std::fs::write(&broken, "not a project either").unwrap();
        assert!(engine.go_back("Reel", 5).await.unwrap_err().message.contains("nothing was changed"));
        assert_eq!(engine.project_name().await.unwrap(), "Other");
        engine.go_back("Reel", later).await.unwrap();
        assert_eq!((engine.project_name().await.unwrap().as_str(), clips(&engine).await), ("Reel", 2));
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn old_versions_thin_out() {
        // one an hour for 40 days
        let ids: Vec<u64> = (0..960).map(|hour| 20_000 * DAY + hour * 3600).collect();
        let gone = too_many(ids.clone());
        let left: Vec<u64> = ids.iter().copied().filter(|id| !gone.contains(id)).collect();
        assert_eq!(left.len(), NEWEST + DAYS);
        assert!(ids[940..].iter().all(|id| left.contains(id)));
        assert!(too_many(ids[..NEWEST].to_vec()).is_empty());
    }
}
