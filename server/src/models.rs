//! Free models that run on this computer: for cutting people out, for depth and for clean voices.
//! Nothing is downloaded until the person asks for it. Every file is checked against the
//! fingerprint noted here, so a changed or half-loaded one is never used.

use std::path::PathBuf;
use std::sync::Arc;

use rten::{Model, NodeId, RunOptions, ThreadPool, Value as Output, ValueView};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::engine::Engine;
use crate::error::{AppError, Result};

pub struct File<'a> {
    pub name: &'a str,
    pub from: &'a str,
    pub sha256: &'a str,
    pub bytes: u64,
}

pub struct About {
    pub id: &'static str,
    pub name: &'static str,
    does: &'static str,
    licence: &'static str,
    files: &'static [File<'static>],
}

pub const PERSON: &About = &About {
    id: "person",
    name: "Person cutout",
    does: "Finds people in a video: remove, replace or blur the background",
    licence: "MODNet and PP-HumanSeg, Apache-2.0",
    files: &[
        File {
            name: "modnet.onnx",
            from: "https://huggingface.co/Xenova/modnet/resolve/fa2fa546052fba4c08921230a26cc69a333fca12/onnx/model.onnx",
            sha256: "07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9",
            bytes: 25_888_640,
        },
        File {
            name: "pphumanseg.onnx",
            from: "https://huggingface.co/opencv/human_segmentation_pphumanseg/resolve/e876e63603f6c65c1a22576bfd5fc7c07ecf9eb9/human_segmentation_pphumanseg_2023mar.onnx",
            sha256: "552d8a984054e59b5d773d24b9b12022b22046ceb2bbc4c9aaeaceb36a9ddf24",
            bytes: 6_163_938,
        },
    ],
};

pub const DEPTH: &About = &About {
    id: "depth",
    name: "Depth",
    does: "Tells near from far: change focus after filming, add haze, or move through a still picture",
    licence: "Depth Anything V2 Small, Apache-2.0",
    files: &[File {
        name: "depth-anything-v2-small.onnx",
        from: "https://huggingface.co/onnx-community/depth-anything-v2-small/resolve/4472b7362082ad9968fee890ca0f1e5aca36b93d/onnx/model.onnx",
        sha256: "afb6a5c28f3b6bf1618c6e43f02073ef9dfdc70e937502d51603e57b0a1df10c",
        bytes: 99_060_839,
    }],
};

pub const VOICE: &About = &About {
    id: "voice",
    name: "Clean voice",
    does: "Keeps the voice and takes away wind, traffic, fans and echo",
    licence: "DeepFilterNet3, MIT or Apache-2.0",
    files: &[File {
        name: "deepfilternet3.tar.gz",
        from: "https://raw.githubusercontent.com/Rikorose/DeepFilterNet/v0.5.6/models/DeepFilterNet3_onnx.tar.gz",
        sha256: "c94d91f70911001c946e0fabb4aa9adc37045f45a03b56008cb0c8244cb63616",
        bytes: 7_983_136,
    }],
};

pub const MUSIC: &About = &About {
    id: "music",
    name: "Music parts",
    does: "Takes a song apart: drums, bass, melody and vocals, each on its own track",
    licence: "HTDemucs by Meta, MIT",
    files: &[File {
        name: "htdemucs.onnx",
        from: "https://huggingface.co/Ghilda/htdemucs-onnx/resolve/850cd89461d0817276337061c29e6abceb86d75f/htdemucs.onnx",
        sha256: "e528a932a7d091e15938369135569884b62c2193fb11044c3d4a0d4c7b9221af",
        bytes: 174_266_088,
    }],
};

pub const FILL: &About = &About {
    id: "fill",
    name: "Fill the picture",
    does: "Takes small things out of a video and fills the place with what is around it",
    licence: "LaMa by Samsung Research, Apache 2.0",
    files: &[File {
        name: "lama.onnx",
        from: "https://huggingface.co/Carve/LaMa-ONNX/resolve/c3c0c9e468934d62e79c329e35d82dd09ff8c444/lama_fp32.onnx",
        sha256: "1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6",
        bytes: 208_044_816,
    }],
};

const ALL: [&About; 5] = [PERSON, DEPTH, VOICE, MUSIC, FILL];

/// Each model downloads once, however often the button is pressed.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Whether a file is there with all its bytes.
pub fn whole(path: &std::path::Path, bytes: u64) -> bool {
    path.metadata().is_ok_and(|m| m.len() == bytes)
}

impl About {
    fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.bytes).sum()
    }
}

impl Engine {
    fn model_path(&self, name: &str) -> PathBuf {
        self.folders.data.join("models").join(name)
    }

    pub fn has_model(&self, about: &About) -> bool {
        about.files.iter().all(|f| whole(&self.model_path(f.name), f.bytes))
    }

    pub fn models(&self) -> Value {
        json!(ALL.map(|a| json!({"id": a.id, "name": a.name, "does": a.does, "licence": a.licence, "bytes": a.bytes(), "installed": self.has_model(a)})))
    }

    /// The files of a model, or a sentence that says how to get it.
    pub fn model_files(&self, about: &About) -> Result<Vec<PathBuf>> {
        if !self.has_model(about) {
            let size = about.bytes() / 1_000_000;
            return Err(AppError::new(
                axum::http::StatusCode::CONFLICT,
                "no_model",
                format!("This needs the free model “{}” ({size} MB) on this computer first. Only the person can download it: in the Editor, open Effects, then Person, depth, sound and clean-up.", about.name),
            ));
        }
        Ok(about.files.iter().map(|f| self.model_path(f.name)).collect())
    }

    /// Download one model. Every open browser sees how far it is.
    pub async fn get_model(self: &Arc<Self>, id: &str) -> Result<Value> {
        let about = ALL.into_iter().find(|a| a.id == id).ok_or_else(|| AppError::not_found("There is no such model"))?;
        let _turn = TURN.lock().await;
        if self.has_model(about) {
            return Ok(self.models());
        }
        self.room_for(about.bytes(), &format!("the model “{}”", about.name))?;
        std::fs::create_dir_all(self.folders.data.join("models"))?;
        let mut done = 0;
        let working = self.working(format!("Downloading {}", about.name), false);
        for file in about.files {
            let path = self.model_path(file.name);
            self.save_file(file, &path, |bytes| {
                done += bytes;
                working.at(done as f64 / about.bytes() as f64);
            }).await?;
        }
        Ok(self.models())
    }

    /// Download a file to its place. It is only there when it is whole and the one that was tested.
    pub async fn save_file(&self, file: &File<'_>, path: &std::path::Path, got: impl FnMut(u64)) -> Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut half = path.as_os_str().to_owned();
        half.push(".half");
        let half = PathBuf::from(half);
        let result = self.fetch(file, &half, got).await;
        if let Err(e) = result.and_then(|()| Ok(std::fs::rename(&half, path)?)) {
            let _ = std::fs::remove_file(&half);
            return Err(e);
        }
        Ok(())
    }

    async fn fetch(&self, file: &File<'_>, to: &std::path::Path, mut got: impl FnMut(u64)) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        let offline = |e: reqwest::Error| AppError::new(axum::http::StatusCode::BAD_GATEWAY, "offline", format!("The model could not be downloaded: {}. Check the internet connection, then try again.", e.without_url()));
        let client = reqwest::Client::builder().connect_timeout(std::time::Duration::from_secs(20)).read_timeout(std::time::Duration::from_secs(60)).build().map_err(offline)?;
        let mut answer = client.get(file.from).send().await.and_then(reqwest::Response::error_for_status).map_err(offline)?;
        let (mut out, mut hash, mut size, mut told) = (tokio::fs::File::create(to).await?, Sha256::new(), 0, 0);
        while let Some(part) = answer.chunk().await.map_err(offline)? {
            size += part.len() as u64;
            if size > file.bytes {
                break;
            }
            hash.update(&part);
            out.write_all(&part).await?;
            if size >= told + 1_000_000 {
                got(size - told);
                told = size;
            }
        }
        got(size.saturating_sub(told));
        out.sync_all().await?;
        let found: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if size != file.bytes || found != file.sha256 {
            return Err(AppError::internal("The downloaded model is not the one that was tested, so it was thrown away. Try again later."));
        }
        Ok(())
    }
}

/// A model that is ready to run.
pub struct Runner {
    model: Model,
}

impl Runner {
    pub fn open(data: Vec<u8>) -> Result<Self> {
        Ok(Self { model: Model::load(data).map_err(|e| AppError::internal(format!("The model could not be opened: {e}")))? })
    }

    fn node(&self, name: &str) -> Result<NodeId> {
        self.model.node_id(name).map_err(AppError::internal)
    }

    /// Run with named inputs, and get the named outputs back as shape and numbers.
    pub fn run(&self, inputs: &[(&str, &Tensor<f32>)], outputs: &[&str], pool: Option<&Arc<ThreadPool>>) -> Result<Vec<Tensor<f32>>> {
        let given = inputs.iter().map(|(name, value)| Ok((self.node(name)?, ValueView::from(value.view()).into()))).collect::<Result<Vec<_>>>()?;
        let wanted = outputs.iter().map(|name| self.node(name)).collect::<Result<Vec<_>>>()?;
        let mut options = RunOptions::default();
        options.thread_pool = pool.cloned();
        let found = self.model.run(given, &wanted, Some(options)).map_err(|e| AppError::internal(format!("The model stopped: {e}")))?;
        found.into_iter().map(|v: Output| v.try_into().map_err(|_| AppError::internal("The model gave no numbers"))).collect()
    }

    /// For a model with one picture in: channels first.
    pub fn see(&self, picture: Vec<f32>, w: usize, h: usize, outputs: &[&str], pool: Option<&Arc<ThreadPool>>) -> Result<Vec<Tensor<f32>>> {
        let input = self.model.input_ids().first().and_then(|id| self.model.node_info(*id)).and_then(|n| n.name().map(String::from)).unwrap_or_default();
        let picture: Tensor<f32> = NdTensor::from_data([1, 3, h, w], picture).into_dyn();
        self.run(&[(&input, &picture)], outputs, pool)
    }
}

/// The files in a .tar.gz, by name without their folder.
pub fn unpack(packed: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    use std::io::Read;
    const BLOCK: usize = 512;
    let mut all = Vec::new();
    flate2::read::GzDecoder::new(packed).take(200_000_000).read_to_end(&mut all)?;
    let (mut at, mut found) = (0, Vec::new());
    while let Some(head) = all.get(at..at + BLOCK).filter(|h| h[0] != 0) {
        let text = |part: &[u8]| String::from_utf8_lossy(part).trim_matches(['\0', ' ']).to_string();
        let size = usize::from_str_radix(&text(&head[124..136]), 8).map_err(|_| AppError::internal("This model file is damaged"))?;
        let data = at.checked_add(BLOCK + size).and_then(|end| all.get(at + BLOCK..end)).ok_or_else(|| AppError::internal("This model file is damaged"))?;
        let name = text(&head[..100]);
        found.push((name.rsplit('/').next().unwrap_or_default().to_string(), data.to_vec()));
        at += BLOCK + size.div_ceil(BLOCK) * BLOCK;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_says_where_it_comes_from() {
        for about in ALL {
            assert!(!about.licence.is_empty() && !about.files.is_empty());
            for file in about.files {
                assert!(file.from.starts_with("https://") && !file.from.contains("/main/"), "{}: a fixed version", file.name);
                assert!(file.sha256.len() == 64 && file.bytes > 0);
            }
        }
    }

    #[test]
    fn a_packed_folder_opens() {
        use std::io::Write;
        let mut tar = vec![0u8; 512];
        tar[..9].copy_from_slice(b"tmp/a.txt");
        tar[124..135].copy_from_slice(b"00000000005");
        tar.extend(b"hello");
        tar.resize(512 * 4, 0);
        let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packer.write_all(&tar).unwrap();
        assert_eq!(unpack(&packer.finish().unwrap()).unwrap(), [("a.txt".to_string(), b"hello".to_vec())]);
        assert!(unpack(b"not a file").is_err());
    }
}
