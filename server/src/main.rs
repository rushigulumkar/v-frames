//! The v-frames server. It listens on this computer only.

mod balance;
mod agent;
mod assets;
mod captions;
mod check;
mod clean;
mod clean_voice;
mod controller;
mod design;
mod dictate;
mod disk;
mod engine;
mod error;
mod files;
mod follow;
mod footage;
mod hardware;
mod indian;
mod inside;
mod joins;
mod lens;
mod library;
mod looks;
mod maker;
mod matches;
mod materials;
mod mcp;
mod models;
mod notes;
mod old_video;
mod past;
mod pencil;
mod policy;
mod programs;
mod projects;
mod recipes;
mod review;
mod scene;
mod scores;
mod seeing;
mod sketch;
mod skills;
mod smooth;
mod shots;
mod sounds;
mod stems;
mod surface;
mod taste;
mod themes;
mod tone;
mod voice;

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::sync::broadcast::error::RecvError;
use tower::ServiceExt;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeFile;

use crate::agent::{Agent, Change, Tool};
use crate::engine::{Edit, EditRequest, Engine, ExportRequest, NewProject};
use crate::error::{AppError, Result};
use crate::materials::Kind;
use crate::mcp::Tools;
use crate::notes::{Approval, Brief, Source};
use crate::recipes::Recipe;

const PORT: u16 = 3013;
/// The largest LUT file that may be added or used.
pub const MOST_LUT_BYTES: usize = 64 * 1024 * 1024;
const WEB_PORT: u16 = 3012;

/// Pictures are big: their memory is kept for the next one.
#[global_allocator]
static MEMORY: vframes_memory::Keeping = vframes_memory::Keeping;

struct Shared {
    engine: Arc<Engine>,
    agent: Arc<Agent>,
    tools: Arc<Tools>,
}

type App = State<Arc<Shared>>;
type Answer = Result<Json<Value>>;

fn main() -> std::io::Result<()> {
    // before there are any other threads
    if !vframes_memory::settle() {
        eprintln!("Linux keeps its own memory limits: v-frames may hold more than it needs.");
    }
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(serve_app())
}

async fn serve_app() -> std::io::Result<()> {
    hardware::register();
    let data = std::env::var_os("VFRAMES_DATA").map_or_else(|| PathBuf::from("../data"), PathBuf::from);
    std::fs::create_dir_all(&data)?;
    let engine = Engine::open(&std::path::absolute(data)?)?;
    engine.open_last().await;
    let (tools, lines) = Tools::new(engine.clone());
    let shared = Arc::new(Shared {
        engine: engine.clone(),
        agent: Agent::new(engine.clone(), tools.clone(), lines, PORT),
        tools,
    });
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", PORT)).await?;
    println!("v-frames server is ready. Open http://localhost:{WEB_PORT}");
    let work = tokio::spawn(engine.clone().run());
    let resting = engine.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            vframes_memory::release_unused();
            if resting.resting().await {
                let _ = tokio::task::spawn_blocking(vframes_memory::tidy).await;
            }
        }
    });
    let web = axum::serve(listener, router(shared.clone())).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    });
    // Open event streams never end by themselves, so don't wait for them for long.
    tokio::select! {
        done = web => done?,
        () = async { let _ = tokio::signal::ctrl_c().await; tokio::time::sleep(Duration::from_secs(2)).await; } => {}
    }
    work.abort();
    shared.agent.stop();
    engine.close();
    Ok(())
}

fn router(shared: Arc<Shared>) -> Router {
    // Files come straight from the browser: Next.js cuts what it passes on at 10 MB.
    let from_the_web_app = CorsLayer::new()
        .allow_origin([HeaderValue::from_static("http://localhost:3012"), HeaderValue::from_static("http://127.0.0.1:3012")])
        .allow_methods([Method::POST])
        .allow_headers([header::CONTENT_TYPE]);
    Router::new()
        .route("/api/health", get(|| async { Json(json!({"ok": true, "version": env!("CARGO_PKG_VERSION")})) }))
        .route("/api/state", get(state))
        .route("/api/events", get(events))
        // projects and formats
        .route("/api/projects", get(projects).post(new_project))
        .route("/api/projects/open", post(open_project))
        .route("/api/projects/save", post(save))
        .route("/api/projects/rename", post(rename_project))
        .route("/api/projects/delete", post(delete_project))
        .route("/api/projects/deleted", get(|State(app): App| async move { Json(app.engine.deleted_projects()) }))
        .route("/api/projects/deleted/{id}/restore", post(bring_back))
        .route("/api/projects/deleted/{id}/remove", post(delete_for_good))
        .route("/api/projects/versions", get(versions).post(go_back))
        .route("/api/projects/versions/keep", post(name_version))
        .route("/api/projects/versions/{id}/differences", get(|State(app): App, Path(id): Path<u64>| async move { app.engine.differences(id).await.map(Json) }))
        .route("/api/footage", get(footage))
        .route("/api/matches/{clip}", get(|State(app): App, Path(clip): Path<u64>| async move { app.engine.matches_of(clip).await.map(Json) }))
        .route("/api/library", get(|State(app): App, Query(wanted): Query<Wanted>| async move { app.engine.find_free(wanted.kind, &wanted.words, wanted.only, wanted.credit).await.map(Json) }))
        .route("/api/library/add", post(|State(app): App, Json(chosen): Json<Chosen>| async move { app.engine.add_free(chosen.kind, chosen.place, &chosen.id).await.map(Json) }))
        .route("/api/library/keys", get(|State(app): App| async move { Json(app.engine.library.saved()) }).post(|State(app): App, Json(new): Json<LibraryKey>| async move { app.engine.library.save_key(new.place, &new.key).await.map(Json) }))
        .route("/api/video", post(open_video))
        .route("/api/notes", get(notes))
        .route("/api/notes/brief", post(brief))
        .route("/api/notes/plan", post(plan))
        .route("/api/notes/plan/shots", get(|State(app): App| async move { app.engine.planned_shots().await.map(Json) }))
        .route("/api/notes/source", post(source))
        .route("/api/lock", post(lock))
        .route("/api/looks", get(|State(app): App| async move { app.engine.looks().await.map(Json) }).post(save_look))
        .route("/api/looks/delete", post(delete_look))
        .route("/api/taste", get(my_taste).post(change_taste))
        .route("/api/scores", get(scores).post(score))
        // materials
        .route("/api/luts", get(luts).post(add_lut).layer::<_, Infallible>(DefaultBodyLimit::max(MOST_LUT_BYTES)))
        .route("/api/items/{item}/proxy", post(proxy))
        .route("/api/materials/{kind}", post(upload).layer::<_, Infallible>(DefaultBodyLimit::disable()).layer::<_, Infallible>(from_the_web_app.clone()))
        .route("/api/materials/{kind}/from-path", post(from_path))
        .route("/api/items/{item}/delete", post(delete_material))
        .route("/api/items/{item}/thumb", get(thumb))
        .route("/api/items/{item}/waveform", get(waveform))
        .route("/api/items/{item}/beats", get(beats))
        .route("/api/items/{item}/shots", get(shots))
        .route("/api/items/{item}/lens", get(|State(app): App, Path(item): Path<u64>| async move { app.engine.lens(item).await.map(Json) }))
        // voice, sounds, words and captions
        .route("/api/voices", get(|State(app): App| async move { Json(voice::list(app.engine.indian_voices().await)) }))
        .route("/api/voices/speak", post(speak))
        .route("/api/voices/indian", post(|State(app): App| async move { app.engine.get_indian_voices().await?;
            Ok::<_, AppError>(Json(voice::list(app.engine.indian_voices().await)))
         }))
        .route("/api/items/{item}/voiceover", get(voiceover_file))
        .route("/api/sounds", get(|State(app): App| async move { Json(maker::describe(&app.engine)) }))
        .route("/api/sounds/make", post(make_sound))
        .route("/api/transcript", get(transcript).post(transcribe))
        .route("/api/captions", post(caption))
        .route("/api/dictate", get(can_dictate).post(dictate).layer::<_, Infallible>(DefaultBodyLimit::max(dictate::MOST_BYTES)).layer::<_, Infallible>(from_the_web_app))
        // editing
        .route("/api/commands", get(commands))
        .route("/api/command", post(command))
        .route("/api/edit", post(edit))
        .route("/api/recipe", post(recipe))
        .route("/api/frame", get(frame))
        .route("/api/audio", get(audio))
        .route("/api/scopes", get(scopes))
        .route("/api/review", get(review_edit))
        // models on this computer
        .route("/api/models", get(|State(app): App| async move { Json(app.engine.models()) }))
        .route("/api/models/{id}", post(get_model))
        .route("/api/looking/stop", post(|| async { seeing::stop(); Json(json!({"stopped": true})) }))
        // finishing
        .route("/api/exports", get(reports).post(export))
        .route("/api/exports/{job}/file", get(exported))
        .route("/api/exports/files", get(exported_files))
        .route("/api/exports/files/{name}", get(exported_named))
        .route("/api/exports/files/{name}/delete", post(delete_export))
        .route("/api/render-devices", get(|| async { Json(hardware::describe().await) }))
        // the AI
        .route("/api/agents", get(agents))
        .route("/api/agents/{tool}", post(change_service))
        .route("/api/agents/{tool}/models", get(models))
        .route("/api/agents/{tool}/limit", get(limit))
        .route("/api/chat", get(history).post(send))
        .route("/api/chat/stop", post(stop))
        .route("/api/chat/new", post(start_again))
        .route("/mcp", post(tools))
        .layer(middleware::from_fn(only_this_computer))
        .with_state(shared)
}

/// Other websites open in the same browser must not reach the project: the address has to be this
/// computer, and a page that sends a request has to be the v-frames web app.
async fn only_this_computer(request: Request, next: Next) -> Response {
    if allowed(request.headers()) { next.run(request).await } else { AppError::new(StatusCode::FORBIDDEN, "forbidden", "Only the v-frames app on this computer may do this").into_response() }
}

fn allowed(headers: &HeaderMap) -> bool {
    let local = |host: &str| {
        let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
        name == "localhost" || name == "127.0.0.1"
    };
    let ok = |name: &str, test: &dyn Fn(&str) -> bool| headers.get_all(name).iter().all(|v| v.to_str().is_ok_and(test));
    let web = [format!("http://localhost:{WEB_PORT}"), format!("http://127.0.0.1:{WEB_PORT}")];
    // A browser says when another page loads an address as a picture or video. That sends no origin.
    let ours = headers.contains_key(header::ORIGIN) || ok("sec-fetch-site", &|site| site == "same-origin" || site == "none");
    ours && headers.contains_key(header::HOST) && ok("host", &local) && ok("x-forwarded-host", &local) && ok("origin", &|o| web.iter().any(|w| w == o))
}

async fn state(State(app): App) -> Answer {
    Ok(Json(app.engine.state().await?))
}

async fn events(State(app): App) -> Sse<impl Stream<Item = std::result::Result<Event, Infallible>>> {
    let stream = futures_util::stream::unfold(app.engine.subscribe(), |mut events| async move {
        let event = match events.recv().await {
            Ok(event) => event,
            // this browser fell behind: tell it to read everything again
            Err(RecvError::Lagged(_)) => json!({"type": "reload"}),
            Err(RecvError::Closed) => return None,
        };
        Some((Ok(Event::default().data(event.to_string())), events))
    });
    let hello = futures_util::stream::once(async { Ok(Event::default().data(json!({"type": "hello"}).to_string())) });
    Sse::new(hello.chain(stream)).keep_alive(KeepAlive::new().interval(Duration::from_secs(10)))
}

async fn projects(State(app): App) -> Answer {
    Ok(Json(json!(app.engine.projects()?)))
}

async fn new_project(State(app): App, Json(p): Json<NewProject>) -> Answer {
    app.agent.idle()?;
    Ok(Json(app.engine.new_project(p).await?))
}

#[derive(Deserialize)]
struct Name {
    name: String,
}

async fn open_project(State(app): App, Json(p): Json<Name>) -> Answer {
    app.agent.idle()?;
    Ok(Json(app.engine.open_project(p.name).await?))
}

#[derive(Deserialize)]
struct Rename {
    name: String,
    to: String,
}

async fn rename_project(State(app): App, Json(r): Json<Rename>) -> Answer {
    app.agent.free(&r.name)?;
    let (old, new) = app.engine.rename_project(&r.name, &r.to).await?;
    app.agent.moved(&old).await;
    Ok(Json(json!({"name": new})))
}

async fn delete_project(State(app): App, Json(p): Json<Name>) -> Answer {
    app.agent.free(&p.name)?;
    let name = app.engine.delete_project(&p.name).await?;
    app.agent.moved(&name).await;
    Ok(Json(app.engine.deleted_projects()))
}

async fn bring_back(State(app): App, Path(id): Path<u64>) -> Answer {
    Ok(Json(json!({"name": app.engine.bring_back(id).await?})))
}

async fn delete_for_good(State(app): App, Path(id): Path<u64>) -> Answer {
    app.engine.delete_for_good(id)?;
    Ok(Json(app.engine.deleted_projects()))
}

async fn versions(State(app): App, Query(p): Query<Name>) -> Answer {
    Ok(Json(json!(app.engine.versions(&p.name)?)))
}

async fn name_version(State(app): App, Json(label): Json<Name>) -> Answer {
    app.engine.name_version(&label.name).await?;
    Ok(Json(json!(app.engine.versions(&app.engine.project_name().await?)?)))
}

/// A search in the free library.
#[derive(Deserialize)]
struct Wanted {
    kind: Kind,
    words: String,
    /// Ask just this library.
    only: Option<library::Place>,
    /// Also show works that need a credit line.
    #[serde(default)]
    credit: bool,
}

/// A work of a free library.
#[derive(Deserialize)]
struct Chosen {
    kind: Kind,
    #[serde(default)]
    place: library::Place,
    id: String,
}

/// A key for a free library. An empty one removes what was saved.
#[derive(Deserialize)]
struct LibraryKey {
    place: library::Place,
    key: String,
}

async fn footage(State(app): App, Query(wanted): Query<Name>) -> Answer {
    Ok(Json(app.engine.find_footage(wanted.name).await?))
}

#[derive(Deserialize)]
struct Earlier {
    name: String,
    id: u64,
}

async fn go_back(State(app): App, Json(v): Json<Earlier>) -> Answer {
    app.agent.idle()?;
    let state = app.engine.go_back(&v.name, v.id).await?;
    app.agent.note("You went back to an earlier version of this video").await;
    Ok(Json(state))
}

async fn save(State(app): App) -> Answer {
    Ok(Json(app.engine.save().await?))
}

async fn notes(State(app): App) -> Answer {
    Ok(Json(json!(app.engine.notes().await?)))
}

async fn brief(State(app): App, Json(brief): Json<Brief>) -> Answer {
    Ok(Json(json!(app.engine.change_notes(move |n| Ok(n.brief = brief)).await?)))
}

#[derive(Deserialize)]
struct Decision {
    approved: bool,
}

/// Approve the AI tool's plan, or take it away.
async fn plan(State(app): App, Json(d): Json<Decision>) -> Answer {
    let summary = app.engine.notes().await?.plan.map(|p| p.summary).unwrap_or_default();
    let changed = app.engine.change_notes(move |n| {
        let plan = n.plan.as_mut().ok_or_else(|| AppError::bad("There is no plan to decide on"))?;
        if d.approved {
            plan.approval = Approval::Approved;
        } else {
            n.plan = None;
        }
        Ok(())
    });
    let changed = changed.await?;
    let decision = if d.approved { "approved your plan" } else { "turned down your plan" };
    app.engine.taste.person_did(&app.engine.project_name().await?, &format!("{decision}: {summary}"));
    Ok(Json(json!(changed)))
}

#[derive(Deserialize)]
struct SourceOf {
    item: u64,
    source: Source,
}

async fn source(State(app): App, Json(s): Json<SourceOf>) -> Answer {
    Ok(Json(json!(app.engine.change_notes(move |n| Ok(drop(n.sources.insert(s.item, s.source)))).await?)))
}

/// Save a file from the browser straight to disk, then add it to the project.
async fn upload(State(app): App, Path(kind): Path<Kind>, Query(q): Query<Name>, headers: HeaderMap, body: Body) -> Answer {
    let size = headers.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse().ok()).unwrap_or(0);
    app.engine.room_for(size, &q.name)?;
    let path = app.engine.material_path(kind, &q.name)?;
    let saved = async {
        let mut file = tokio::fs::File::create_new(&path).await?;
        let mut parts = body.into_data_stream();
        while let Some(part) = parts.next().await {
            file.write_all(&part.map_err(|_| AppError::bad("The upload stopped before it was complete"))?).await?;
        }
        file.flush().await?;
        app.engine.add_material(path.clone(), kind).await
    }
    .await;
    if saved.is_err() {
        // this file was made just now, by this upload
        let _ = tokio::fs::remove_file(&path).await;
    }
    Ok(Json(saved?))
}

#[derive(Deserialize)]
struct FromPath {
    path: PathBuf,
}

/// Use a file where it is, without copying it. Good for very large footage.
async fn from_path(State(app): App, Path(kind): Path<Kind>, Json(p): Json<FromPath>) -> Answer {
    Ok(Json(app.engine.add_material(p.path, kind).await?))
}

async fn delete_material(State(app): App, Path(item): Path<u64>) -> Answer {
    Ok(Json(app.engine.delete_material(item).await?))
}

#[derive(Deserialize)]
struct At {
    t: Option<i64>,
    w: Option<u32>,
    /// An earlier version of the project.
    version: Option<u64>,
}

async fn thumb(State(app): App, Path(item): Path<u64>, Query(q): Query<At>) -> Result<Response> {
    Ok(jpeg(app.engine.thumbnail(item, q.t.unwrap_or(0)).await?))
}

async fn frame(State(app): App, Query(q): Query<At>) -> Result<Response> {
    let width = q.w.unwrap_or(720);
    Ok(jpeg(match q.version {
        Some(id) => app.engine.frame_of_version(id, q.t, width).await?,
        None => app.engine.frame(q.t, width).await?,
    }))
}

fn jpeg(bytes: Vec<u8>) -> Response {
    ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "private, max-age=600")], bytes).into_response()
}

async fn waveform(State(app): App, Path(item): Path<u64>) -> Result<Response> {
    let peaks = app.engine.waveform(item).await?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], peaks.to_vec()).into_response())
}

async fn beats(State(app): App, Path(item): Path<u64>) -> Answer {
    Ok(Json(app.engine.beats(item).await?))
}

async fn shots(State(app): App, Path(item): Path<u64>) -> Answer {
    Ok(Json(app.engine.shots(item).await?))
}

#[derive(Deserialize)]
struct Speak {
    text: String,
    voice: String,
    /// Put it on the voice track at this time, in ticks, or at the next free spot after it.
    place: Option<i64>,
}

async fn speak(State(app): App, Json(r): Json<Speak>) -> Answer {
    let added = mcp::voice_over(&app.engine, &r.text, &r.voice).await?;
    placed(&app, added, r.place).await
}

#[derive(Deserialize)]
struct MakeSound {
    #[serde(flatten)]
    sound: maker::Wanted,
    /// Put it on its usual track at this time, in ticks, or at the next free spot after it.
    place: Option<i64>,
}

async fn make_sound(State(app): App, Json(r): Json<MakeSound>) -> Answer {
    let added = app.engine.make_sound(r.sound).await?;
    placed(&app, added, r.place).await
}

/// Put a new material on the timeline, if the person wants that.
async fn placed(app: &Shared, mut added: Value, place: Option<i64>) -> Answer {
    if let Some(time) = place {
        let item = added["item"].as_u64().unwrap_or_default();
        added["placed"] = mcp::run_recipe(&app.engine, None, Recipe::Place { item, onto: None, time: Some(time), exact: false }).await?;
    }
    Ok(Json(added))
}

async fn transcript(State(app): App) -> Answer {
    Ok(Json(app.engine.with(|s| Ok(s.execute("transcript.inspect", json!({}))?)).await?))
}

#[derive(Deserialize)]
struct Transcribe {
    items: Vec<u64>,
    language: Option<String>,
    model: Option<String>,
}

/// Turn speech into text in the background. The words arrive with a `changed` event.
async fn transcribe(State(app): App, Json(r): Json<Transcribe>) -> Answer {
    let mut request = json!({"items": r.items, "language": r.language.unwrap_or_else(|| "auto".into()), "wait": false});
    if let Some(model) = r.model {
        request["model"] = json!(model);
    }
    Ok(Json(app.engine.with(move |s| Ok(s.execute("transcript.generate", request)?)).await?))
}

async fn can_dictate(State(app): App) -> Answer {
    Ok(Json(dictate::describe(speech_model(&app).await?)))
}

/// Turn a recording from the microphone into text for the message box.
async fn dictate(State(app): App, sound: Bytes) -> Answer {
    Ok(Json(dictate::write_down(speech_model(&app).await?, &sound).await?))
}

async fn speech_model(app: &Shared) -> Result<String> {
    app.engine.with(|s| Ok(s.prefs.media_analysis.whisper_model.clone())).await
}

/// Waveform, colour circle and histogram of one moment, for the graphs beside the player.
async fn scopes(State(app): App, Query(q): Query<At>) -> Answer {
    let mut request = json!({"scopes": ["parade", "waveform", "vectorscopeYuv", "histogram"], "waveformType": "luma", "columns": 96, "peaks": 48, "scale": 0.25});
    if let Some(time) = q.t {
        request["time"] = json!(time);
    }
    Ok(Json(app.engine.with(move |s| Ok(s.execute("scopes.read", request)?)).await?))
}

async fn review_edit(State(app): App) -> Answer {
    Ok(Json(app.engine.review().await?))
}

async fn my_taste(State(app): App) -> Json<Value> {
    // without an open project there is simply nothing new to measure
    let _ = app.engine.measure_video().await;
    Json(app.engine.taste.all())
}

async fn change_taste(State(app): App, Json(c): Json<taste::Change>) -> Answer {
    app.engine.taste.change(c)?;
    Ok(Json(app.engine.taste.all()))
}

async fn scores(State(app): App) -> Json<Value> {
    Json(scores::summary(&scores::scores(&app.engine.folders.data)))
}

async fn score(State(app): App, Json(s): Json<scores::Score>) -> Answer {
    let (project, stars, why) = (s.project.clone(), s.stars, s.why.trim().to_string());
    let summary = scores::score(&app.engine.folders.data, s)?;
    app.engine.taste.person_did(&project, format!("gave the finished video {stars} of 5 stars. {why}").trim());
    Ok(Json(summary))
}

async fn luts(State(app): App) -> Answer {
    let mut names: Vec<String> = std::fs::read_dir(&app.engine.folders.luts)?.filter_map(|f| f.ok()?.file_name().into_string().ok()).collect();
    names.sort_unstable();
    Ok(Json(json!(names)))
}

async fn add_lut(State(app): App, Query(q): Query<Name>, body: axum::body::Bytes) -> Answer {
    let name = crate::engine::clean_name(&q.name).filter(|n| n.to_ascii_lowercase().ends_with(".cube")).ok_or_else(|| AppError::bad("Choose a .cube file"))?;
    if !String::from_utf8_lossy(&body).contains("LUT_3D_SIZE") && !String::from_utf8_lossy(&body).contains("LUT_1D_SIZE") {
        return Err(AppError::bad("This is not a .cube LUT"));
    }
    std::fs::write(app.engine.folders.luts.join(&name), &body)?;
    luts(State(app)).await
}

/// Make a small copy of heavy footage in the background. The player uses it; exports don't.
async fn proxy(State(app): App, Path(item): Path<u64>) -> Answer {
    let to = app.engine.folders.proxies.to_string_lossy().to_string();
    Ok(Json(app.engine.with(move |s| Ok(s.execute("media.createProxies", json!({"items": [item], "destination": to, "wait": false}))?)).await?))
}

async fn caption(State(app): App, Json(r): Json<captions::Request>) -> Answer {
    Ok(Json(app.engine.with(move |s| captions::create(s, &r)).await?))
}

async fn commands() -> Json<Value> {
    let list: Vec<Value> = filmcraft_engine::command_specs()
        .iter()
        .filter(|c| policy::is_edit(c.id))
        .map(|c| json!({"id": c.id, "label": c.label, "params": c.params}))
        .collect();
    Json(json!(list))
}

#[derive(Deserialize)]
struct Lock {
    locked: bool,
}

/// Only the person decides that the picture is final, or that it isn't after all.
async fn lock(State(app): App, Json(l): Json<Lock>) -> Answer {
    app.engine.lock_picture(l.locked).await?;
    app.engine.state().await.map(Json)
}

#[derive(Deserialize)]
struct Look {
    #[serde(default)]
    clip: u64,
    name: String,
}

async fn save_look(State(app): App, Json(l): Json<Look>) -> Answer {
    app.engine.save_look(l.clip, &l.name).await.map(Json)
}

async fn delete_look(State(app): App, Json(l): Json<Look>) -> Answer {
    app.engine.delete_look(l.name).await.map(Json)
}

async fn command(State(app): App, Json(c): Json<Edit>) -> Answer {
    let undo = if c.id == "edit.undo" { app.engine.state().await?["undo"].as_str().map(String::from) } else { None };
    let done = app.engine.command(c).await?;
    if let Some(label) = undo.filter(|label| app.agent.made(label)) {
        app.engine.taste.person_did(&app.engine.project_name().await?, &format!("took back your edit: {label}"));
    }
    Ok(Json(done))
}

async fn edit(State(app): App, Json(r): Json<EditRequest>) -> Answer {
    Ok(Json(app.engine.edit(r).await?))
}

#[derive(Deserialize)]
struct RecipeRequest {
    version: Option<String>,
    #[serde(flatten)]
    recipe: Recipe,
}

/// Put another video of the project on the timeline: the original, a copy, or the inside of a group.
async fn open_video(State(app): App, Json(v): Json<Video>) -> Answer {
    Ok(Json(app.engine.with(move |s| engine::open_video(s, v.item)).await?))
}

#[derive(Deserialize)]
struct Video {
    item: u64,
}

async fn recipe(State(app): App, Json(r): Json<RecipeRequest>) -> Answer {
    Ok(Json(mcp::run_recipe(&app.engine, r.version, r.recipe).await?))
}

/// The person pressed Download. No AI tool can.
async fn get_model(State(app): App, Path(id): Path<String>) -> Answer {
    let models = app.engine.get_model(&id).await?;
    app.engine.look_ahead();
    Ok(Json(models))
}

#[derive(Deserialize)]
struct Part {
    start: f64,
    seconds: f64,
}

async fn audio(State(app): App, Query(p): Query<Part>) -> Result<Response> {
    Ok(([(header::CONTENT_TYPE, "audio/wav")], app.engine.sound(p.start, p.seconds).await?).into_response())
}

async fn export(State(app): App, Json(r): Json<ExportRequest>) -> Answer {
    Ok(Json(app.engine.export(r).await?))
}

async fn reports(State(app): App) -> Json<Value> {
    Json(app.engine.reports())
}

async fn exported_files(State(app): App) -> Answer {
    Ok(Json(app.engine.exported_files().await?))
}

async fn delete_export(State(app): App, Path(name): Path<String>) -> Answer {
    app.engine.delete_export(&name)?;
    Ok(Json(app.engine.exported_files().await?))
}

async fn exported(State(app): App, Path(job): Path<u64>, request: Request) -> Result<Response> {
    serve(app.engine.exported_file(job).await?, request).await
}

async fn exported_named(State(app): App, Path(name): Path<String>, request: Request) -> Result<Response> {
    serve(app.engine.exported_file_named(&name)?, request).await
}

/// A voiceover as a file, for the person to keep or use somewhere else.
async fn voiceover_file(State(app): App, Path(item): Path<u64>, request: Request) -> Result<Response> {
    serve(app.engine.voiceover_file(item)?, request).await
}

async fn serve(path: PathBuf, request: Request) -> Result<Response> {
    match ServeFile::new(path).oneshot(request).await {
        Ok(response) => Ok(response.into_response()),
        Err(never) => match never {},
    }
}

async fn agents(State(app): App) -> Json<Value> {
    Json(app.agent.available().await)
}

async fn change_service(State(app): App, Path(tool): Path<Tool>, Json(change): Json<Change>) -> Answer {
    Ok(Json(app.agent.change_service(tool, change).await?))
}

async fn models(State(app): App, Path(tool): Path<Tool>) -> Answer {
    Ok(Json(app.agent.models(tool).await?))
}

async fn limit(State(app): App, Path(tool): Path<Tool>) -> Json<Value> {
    Json(app.agent.limit(tool).await)
}

async fn history(State(app): App) -> Answer {
    Ok(Json(app.agent.history().await?))
}

#[derive(Deserialize)]
struct Message {
    text: String,
    /// The AI tool to ask. Without it, the one used last.
    tool: Option<Tool>,
}

async fn send(State(app): App, Json(m): Json<Message>) -> Answer {
    Ok(Json(app.agent.send(m.tool, m.text).await?))
}

async fn stop(State(app): App) -> Json<Value> {
    app.agent.stop();
    Json(json!({"working": false}))
}

async fn start_again(State(app): App) -> Answer {
    Ok(Json(app.agent.start_again().await?))
}

async fn tools(State(app): App, Json(message): Json<Value>) -> Response {
    match app.tools.answer(message).await {
        Some(answer) => Json(answer).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(list: &[(&'static str, &str)]) -> HeaderMap {
        list.iter().map(|(k, v)| (header::HeaderName::from_static(k), v.parse().unwrap())).collect()
    }

    #[test]
    fn only_the_web_app_and_local_programs_get_in() {
        assert!(allowed(&headers(&[("host", "127.0.0.1:3013")])));
        assert!(allowed(&headers(&[("host", "127.0.0.1:3013"), ("origin", "http://localhost:3012")])));
        assert!(!allowed(&headers(&[("host", "127.0.0.1:3013"), ("origin", "https://example.com")])));
        assert!(!allowed(&headers(&[("host", "evil.example:3013")])));
        assert!(!allowed(&headers(&[("host", "localhost:3013"), ("x-forwarded-host", "evil.example")])));
        assert!(!allowed(&headers(&[])));
    }

    #[test]
    fn another_website_cannot_load_our_pictures() {
        let from = |site: &str| headers(&[("host", "127.0.0.1:3013"), ("sec-fetch-site", site)]);
        assert!(allowed(&from("same-origin")) && allowed(&from("none")));
        assert!(!allowed(&from("cross-site")) && !allowed(&from("same-site")));
        // the web app sends large files straight to the server, from its own address
        assert!(allowed(&headers(&[("host", "127.0.0.1:3013"), ("origin", "http://localhost:3012"), ("sec-fetch-site", "cross-site")])));
    }
}
