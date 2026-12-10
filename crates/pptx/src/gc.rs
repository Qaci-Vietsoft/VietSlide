use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use model::AssetId;

use crate::error::{PptxError, SaveMode};
use crate::patch::{PptxDocument, SaveOutput};

/// Thread-safe registry of asset roots pinned by in-flight save/export snapshots.
#[derive(Debug, Default, Clone)]
pub struct InFlightSnapshotRegistry {
    next_id: Arc<AtomicU64>,
    active: Arc<Mutex<BTreeMap<u64, HashSet<AssetId>>>>,
}

impl InFlightSnapshotRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pins `asset_ids` as live GC roots until the returned [`InFlightSnapshotGuard`] is dropped.
    pub fn pin(&self, asset_ids: HashSet<AssetId>) -> InFlightSnapshotGuard {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        {
            let mut guard = self
                .active
                .lock()
                .expect("snapshot registry mutex poisoned");
            guard.insert(id, asset_ids);
        }
        InFlightSnapshotGuard {
            id,
            active: Arc::clone(&self.active),
        }
    }

    /// Returns the union of all [`AssetId`]s currently pinned by in-flight snapshots.
    pub fn active_roots(&self) -> HashSet<AssetId> {
        let guard = self
            .active
            .lock()
            .expect("snapshot registry mutex poisoned");
        let mut out = HashSet::new();
        for set in guard.values() {
            out.extend(set.iter().copied());
        }
        out
    }

    pub fn active_count(&self) -> usize {
        let guard = self
            .active
            .lock()
            .expect("snapshot registry mutex poisoned");
        guard.len()
    }
}

/// RAII guard that automatically releases an in-flight snapshot's GC roots on drop.
#[derive(Debug)]
pub struct InFlightSnapshotGuard {
    id: u64,
    active: Arc<Mutex<BTreeMap<u64, HashSet<AssetId>>>>,
}

impl Drop for InFlightSnapshotGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.active.lock() {
            guard.remove(&self.id);
        }
    }
}

/// Complete breakdown of live asset GC roots across RAM model, undo/redo history,
/// retained passthrough package parts, and in-flight save/export snapshots.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetGcRoots {
    pub model_roots: HashSet<AssetId>,
    pub history_roots: HashSet<AssetId>,
    pub passthrough_roots: HashSet<AssetId>,
    pub in_flight_roots: HashSet<AssetId>,
}

impl AssetGcRoots {
    pub fn collect(
        doc: &PptxDocument,
        history_roots: &HashSet<AssetId>,
        snapshots: &InFlightSnapshotRegistry,
    ) -> Self {
        Self {
            model_roots: doc.deck.referenced_asset_ids(),
            history_roots: history_roots.clone(),
            passthrough_roots: doc.retained_passthrough_asset_ids(),
            in_flight_roots: snapshots.active_roots(),
        }
    }

    pub fn all_roots(&self) -> HashSet<AssetId> {
        let mut all = HashSet::new();
        all.extend(self.model_roots.iter().copied());
        all.extend(self.history_roots.iter().copied());
        all.extend(self.passthrough_roots.iter().copied());
        all.extend(self.in_flight_roots.iter().copied());
        all
    }
}

/// Collects unreferenced assets from `doc.deck.assets` while preserving every asset
/// reachable from the model, undo/redo history, retained passthrough XML, or in-flight snapshots.
///
/// Returns the number of collected (removed) assets.
pub fn collect_unused_assets(
    doc: &mut PptxDocument,
    history_roots: &HashSet<AssetId>,
    snapshots: &InFlightSnapshotRegistry,
) -> usize {
    let roots = AssetGcRoots::collect(doc, history_roots, snapshots).all_roots();
    doc.deck.assets.retain_roots(&roots)
}

/// Exports `doc` into an isolated PPTX output package and ZIP byte buffer.
///
/// - Pins the snapshot's assets in `snapshots` while building the export.
/// - Output package contains only media referenced by the exported deck and retained passthrough parts.
/// - NEVER mutates or GCs `doc.deck` or `doc.deck.assets`.
pub fn export_isolated_pptx(
    doc: &PptxDocument,
    mode: SaveMode,
    snapshots: &InFlightSnapshotRegistry,
) -> Result<SaveOutput, PptxError> {
    let mut pinned = doc.deck.referenced_asset_ids();
    pinned.extend(doc.retained_passthrough_asset_ids());
    let _guard = snapshots.pin(pinned);
    doc.save_to_bytes(mode)
}
