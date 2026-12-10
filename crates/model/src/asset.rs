use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};

/// Stable identifier for an asset in [`AssetStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct AssetId(pub u64);

/// Supported Phase 0 raster image formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    Png,
    Jpeg,
}

/// Binary asset stored in the deck's in-memory asset store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRecord {
    pub id: AssetId,
    pub format: ImageFormat,
    pub sha256: String,
    pub bytes: Vec<u8>,
}

/// Content-addressed / ID-indexed store of binary assets referenced by slides and history.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetStore {
    next_asset_id: u64,
    assets: BTreeMap<AssetId, AssetRecord>,
}

impl AssetStore {
    pub fn new() -> Self {
        Self {
            next_asset_id: 1,
            assets: BTreeMap::new(),
        }
    }

    /// Inserts an image asset and returns its stable [`AssetId`].
    /// If an identical `(format, sha256)` asset already exists, its existing ID is reused.
    pub fn insert_image(&mut self, format: ImageFormat, bytes: Vec<u8>) -> AssetId {
        let sha256 = compute_sha256_hex(&bytes);
        if let Some(existing) = self
            .assets
            .values()
            .find(|a| a.format == format && a.sha256 == sha256)
        {
            return existing.id;
        }
        let id = AssetId(self.next_asset_id);
        self.next_asset_id += 1;
        self.assets.insert(
            id,
            AssetRecord {
                id,
                format,
                sha256,
                bytes,
            },
        );
        id
    }

    /// Inserts an asset with an explicit record (used by deserialization or tests).
    pub fn insert_record(&mut self, record: AssetRecord) {
        if record.id.0 >= self.next_asset_id {
            self.next_asset_id = record.id.0 + 1;
        }
        self.assets.insert(record.id, record);
    }

    pub fn get(&self, id: AssetId) -> Option<&AssetRecord> {
        self.assets.get(&id)
    }

    pub fn contains(&self, id: AssetId) -> bool {
        self.assets.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.assets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }

    pub fn ids(&self) -> impl Iterator<Item = AssetId> + '_ {
        self.assets.keys().copied()
    }

    /// Retains only assets present in `live_roots` and returns the number of collected assets.
    pub fn retain_roots(&mut self, live_roots: &HashSet<AssetId>) -> usize {
        let before = self.assets.len();
        self.assets.retain(|id, _| live_roots.contains(id));
        before - self.assets.len()
    }
}

pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
