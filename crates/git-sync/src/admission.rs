use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard},
};

use crate::RepositoryIdentity;

#[derive(Clone, Debug, Default)]
pub struct GitOperationRegistry {
    inner: Arc<RegistryInner>,
}

#[derive(Debug, Default)]
struct RegistryInner {
    state: Mutex<RegistryState>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct RegistryState {
    repositories: HashMap<RepositoryIdentity, GateState>,
}

#[derive(Clone, Debug)]
struct GateState {
    active_writers: usize,
    exclusive_operation: Option<String>,
    epoch: u64,
    content_generation: u64,
    /// Paths owned by a conflict waiting for the user, keyed by operation.
    /// Unlike `exclusive_operation`, these block only writes to the listed
    /// paths (and folders containing them).
    conflict_claims: Vec<PathClaim>,
}

#[derive(Clone, Debug)]
struct PathClaim {
    operation_id: String,
    paths: Vec<PathBuf>,
    /// A resolver can take exclusive admission to finish a live conflict.
    /// Interrupted local operations require explicit recovery before resync.
    blocks_sync: bool,
}

impl Default for GateState {
    fn default() -> Self {
        Self {
            active_writers: 0,
            exclusive_operation: None,
            epoch: 1,
            content_generation: 0,
            conflict_claims: Vec::new(),
        }
    }
}

impl GateState {
    fn claims_path(&self, path: &Path) -> bool {
        self.conflict_claims.iter().any(|claim| {
            claim
                .paths
                .iter()
                .any(|claimed| claimed.starts_with(path) || path.starts_with(claimed))
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadEpoch {
    identity: RepositoryIdentity,
    value: u64,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AdmissionError {
    #[error("repository write is temporarily blocked by Git synchronization")]
    Deferred,
    #[error("this path belongs to an unfinished synchronization conflict")]
    ConflictOwned,
    #[error("another Git operation already owns this repository")]
    Busy,
    #[error("repository is not registered")]
    UnknownRepository,
}

#[derive(Debug)]
pub struct WriteAdmission {
    inner: Arc<RegistryInner>,
    identity: Option<RepositoryIdentity>,
}

impl Drop for WriteAdmission {
    fn drop(&mut self) {
        let Some(identity) = self.identity.take() else {
            return;
        };
        let mut state = lock_state(&self.inner);
        if let Some(gate) = state.repositories.get_mut(&identity) {
            gate.active_writers = gate.active_writers.saturating_sub(1);
        }
        self.inner.changed.notify_all();
    }
}

#[derive(Debug)]
pub struct ExclusiveAdmission {
    inner: Arc<RegistryInner>,
    identity: Option<RepositoryIdentity>,
    operation_id: String,
    coalesced: bool,
}

impl ExclusiveAdmission {
    pub fn coalesced(&self) -> bool {
        self.coalesced
    }

    pub fn epoch(&self) -> u64 {
        let state = lock_state(&self.inner);
        self.identity
            .as_ref()
            .and_then(|identity| state.repositories.get(identity))
            .map(|gate| gate.epoch)
            .unwrap_or_default()
    }

    pub fn identity(&self) -> Option<&RepositoryIdentity> {
        self.identity.as_ref()
    }

    pub fn operation_id(&self) -> &str {
        &self.operation_id
    }

    /// Install the recovery boundary before releasing exclusive admission.
    /// Keep the journal operation distinct from the startup assessment that
    /// may be protecting several checkpoints in one repository.
    pub fn claim_recovery_paths(
        &self,
        operation_id: &str,
        paths: Vec<PathBuf>,
    ) -> Result<ConflictClaim, AdmissionError> {
        if self.coalesced {
            return Err(AdmissionError::Busy);
        }
        let identity = self.identity().ok_or(AdmissionError::UnknownRepository)?;
        GitOperationRegistry {
            inner: self.inner.clone(),
        }
        .claim_paths(identity, operation_id, paths, true)
    }
}

impl Drop for ExclusiveAdmission {
    fn drop(&mut self) {
        if self.coalesced {
            return;
        }
        let Some(identity) = self.identity.take() else {
            return;
        };
        let mut state = lock_state(&self.inner);
        if let Some(gate) = state.repositories.get_mut(&identity)
            && gate.exclusive_operation.as_deref() == Some(&self.operation_id)
        {
            gate.exclusive_operation = None;
        }
        self.inner.changed.notify_all();
    }
}

#[derive(Debug)]
pub struct ConflictClaim {
    inner: Arc<RegistryInner>,
    identity: RepositoryIdentity,
    operation_id: String,
    paths: Vec<PathBuf>,
}

impl ConflictClaim {
    pub fn identity(&self) -> &RepositoryIdentity {
        &self.identity
    }

    pub fn operation_id(&self) -> &str {
        &self.operation_id
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

impl Drop for ConflictClaim {
    fn drop(&mut self) {
        let mut state = lock_state(&self.inner);
        if let Some(gate) = state.repositories.get_mut(&self.identity) {
            gate.conflict_claims
                .retain(|claim| claim.operation_id != self.operation_id);
        }
        self.inner.changed.notify_all();
    }
}

impl GitOperationRegistry {
    pub fn register(&self, identity: RepositoryIdentity) {
        lock_state(&self.inner)
            .repositories
            .entry(identity)
            .or_default();
    }

    pub fn unregister(&self, identity: &RepositoryIdentity) -> Result<(), AdmissionError> {
        let mut state = lock_state(&self.inner);
        let gate = state
            .repositories
            .get(identity)
            .ok_or(AdmissionError::UnknownRepository)?;
        if gate.active_writers > 0
            || gate.exclusive_operation.is_some()
            || !gate.conflict_claims.is_empty()
        {
            return Err(AdmissionError::Busy);
        }
        state.repositories.remove(identity);
        Ok(())
    }

    /// Guards `paths` for a conflict waiting on the user. Other paths in the
    /// repository stay writable; the claim is released when dropped.
    pub fn claim_conflict_paths(
        &self,
        identity: &RepositoryIdentity,
        operation_id: &str,
        paths: Vec<PathBuf>,
    ) -> Result<ConflictClaim, AdmissionError> {
        self.claim_paths(identity, operation_id, paths, false)
    }

    fn claim_paths(
        &self,
        identity: &RepositoryIdentity,
        operation_id: &str,
        paths: Vec<PathBuf>,
        blocks_sync: bool,
    ) -> Result<ConflictClaim, AdmissionError> {
        let mut state = lock_state(&self.inner);
        let gate = state
            .repositories
            .get_mut(identity)
            .ok_or(AdmissionError::UnknownRepository)?;
        if gate
            .conflict_claims
            .iter()
            .any(|claim| claim.operation_id == operation_id)
        {
            return Err(AdmissionError::Busy);
        }
        gate.conflict_claims.push(PathClaim {
            operation_id: operation_id.to_string(),
            paths: paths.clone(),
            blocks_sync,
        });
        Ok(ConflictClaim {
            inner: self.inner.clone(),
            identity: identity.clone(),
            operation_id: operation_id.to_string(),
            paths,
        })
    }

    pub fn is_conflict_owned(&self, path: &Path) -> bool {
        lock_state(&self.inner)
            .repositories
            .iter()
            .any(|(identity, gate)| {
                path.starts_with(&identity.worktree_root) && gate.claims_path(path)
            })
    }

    pub fn repository_for_path(&self, path: &Path) -> Option<RepositoryIdentity> {
        lock_state(&self.inner)
            .repositories
            .keys()
            .filter(|identity| path.starts_with(&identity.worktree_root))
            .max_by_key(|identity| identity.worktree_root.components().count())
            .cloned()
    }

    pub fn is_mutating(&self, path: &Path) -> bool {
        lock_state(&self.inner)
            .repositories
            .iter()
            .any(|(identity, gate)| {
                path.starts_with(&identity.worktree_root) && gate.exclusive_operation.is_some()
            })
    }

    pub fn note_edit(&self, path: &Path) {
        for (identity, gate) in &mut lock_state(&self.inner).repositories {
            if path.starts_with(&identity.worktree_root) {
                gate.content_generation = gate.content_generation.wrapping_add(1);
            }
        }
    }

    pub fn content_generation(&self, identity: &RepositoryIdentity) -> u64 {
        lock_state(&self.inner)
            .repositories
            .get(identity)
            .map(|gate| gate.content_generation)
            .unwrap_or_default()
    }

    /// Admitted save completions must settle while an exclusive operation drains.
    pub fn write_epoch_is_current(&self, epoch: &ReadEpoch) -> bool {
        lock_state(&self.inner)
            .repositories
            .get(&epoch.identity)
            .is_some_and(|gate| gate.epoch == epoch.value)
    }

    pub fn try_write(&self, path: &Path) -> Result<WriteAdmission, AdmissionError> {
        let mut state = lock_state(&self.inner);
        let identity = state
            .repositories
            .keys()
            .filter(|identity| path.starts_with(&identity.worktree_root))
            .max_by_key(|identity| identity.worktree_root.components().count())
            .cloned();
        let Some(identity) = identity else {
            return Ok(WriteAdmission {
                inner: self.inner.clone(),
                identity: None,
            });
        };
        let gate = state
            .repositories
            .get_mut(&identity)
            .expect("key selected above");
        if gate.exclusive_operation.is_some() {
            return Err(AdmissionError::Deferred);
        }
        if gate.claims_path(path) {
            return Err(AdmissionError::ConflictOwned);
        }
        gate.active_writers += 1;
        gate.content_generation = gate.content_generation.wrapping_add(1);
        Ok(WriteAdmission {
            inner: self.inner.clone(),
            identity: Some(identity),
        })
    }

    /// Blocks only the calling background worker. New writes are refused as
    /// soon as the operation is registered, then already admitted writers are
    /// drained before this returns.
    pub fn begin_exclusive(
        &self,
        identity: &RepositoryIdentity,
        operation_id: &str,
    ) -> Result<ExclusiveAdmission, AdmissionError> {
        let mut state = lock_state(&self.inner);
        let gate = state
            .repositories
            .get_mut(identity)
            .ok_or(AdmissionError::UnknownRepository)?;
        if gate.conflict_claims.iter().any(|claim| claim.blocks_sync) {
            return Err(AdmissionError::Busy);
        }
        if gate.exclusive_operation.as_deref() == Some(operation_id) {
            return Ok(ExclusiveAdmission {
                inner: self.inner.clone(),
                identity: Some(identity.clone()),
                operation_id: operation_id.to_string(),
                coalesced: true,
            });
        }
        if gate.exclusive_operation.is_some() {
            return Err(AdmissionError::Busy);
        }
        gate.exclusive_operation = Some(operation_id.to_string());
        while state
            .repositories
            .get(identity)
            .is_some_and(|gate| gate.active_writers > 0)
        {
            state = self
                .inner
                .changed
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        let gate = state
            .repositories
            .get_mut(identity)
            .expect("registered gate");
        gate.epoch = gate.epoch.wrapping_add(1).max(1);
        Ok(ExclusiveAdmission {
            inner: self.inner.clone(),
            identity: Some(identity.clone()),
            operation_id: operation_id.to_string(),
            coalesced: false,
        })
    }

    pub fn capture_read_epoch(&self, path: &Path) -> Option<ReadEpoch> {
        let state = lock_state(&self.inner);
        let (identity, gate) = state
            .repositories
            .iter()
            .filter(|(identity, _)| path.starts_with(&identity.worktree_root))
            .max_by_key(|(identity, _)| identity.worktree_root.components().count())?;
        Some(ReadEpoch {
            identity: identity.clone(),
            value: gate.epoch,
        })
    }

    pub fn read_epoch_is_current(&self, epoch: &ReadEpoch) -> bool {
        lock_state(&self.inner)
            .repositories
            .get(&epoch.identity)
            .is_some_and(|gate| gate.epoch == epoch.value && gate.exclusive_operation.is_none())
    }

    pub fn paths_in_repository<'a>(
        &self,
        identity: &RepositoryIdentity,
        paths: impl IntoIterator<Item = &'a Path>,
    ) -> Vec<PathBuf> {
        paths
            .into_iter()
            .filter(|path| path.starts_with(&identity.worktree_root))
            .map(Path::to_path_buf)
            .collect()
    }
}

fn lock_state(inner: &RegistryInner) -> MutexGuard<'_, RegistryState> {
    inner
        .state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread, time::Duration};

    fn identity(root: &Path) -> RepositoryIdentity {
        RepositoryIdentity::new(root.to_path_buf(), root.join(".git"), root.join(".git"))
    }

    #[test]
    fn exclusive_operation_drains_writers_and_invalidates_reads() {
        let root = PathBuf::from("repo");
        let identity = identity(&root);
        let registry = GitOperationRegistry::default();
        registry.register(identity.clone());
        let writer = registry.try_write(&root.join("note.md")).unwrap();
        let epoch = registry.capture_read_epoch(&root.join("note.md")).unwrap();
        let worker = registry.clone();
        let target = identity.clone();
        let (sent, received) = mpsc::channel();
        let thread = thread::spawn(move || {
            let exclusive = worker.begin_exclusive(&target, "sync-1").unwrap();
            sent.send(exclusive).unwrap();
        });
        thread::sleep(Duration::from_millis(30));
        assert!(registry.write_epoch_is_current(&epoch));
        assert!(!registry.read_epoch_is_current(&epoch));
        assert_eq!(
            registry.try_write(&root.join("new.md")).unwrap_err(),
            AdmissionError::Deferred
        );
        drop(writer);
        let exclusive = received.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(!registry.read_epoch_is_current(&epoch));
        drop(exclusive);
        thread.join().unwrap();
        assert!(registry.try_write(&root.join("new.md")).is_ok());
    }

    #[test]
    fn duplicate_operation_is_coalesced_and_membership_excludes_foreign_paths() {
        let root = PathBuf::from("repo");
        let identity = identity(&root);
        let registry = GitOperationRegistry::default();
        registry.register(identity.clone());
        let owner = registry.begin_exclusive(&identity, "same").unwrap();
        let duplicate = registry.begin_exclusive(&identity, "same").unwrap();
        assert!(duplicate.coalesced());
        assert_eq!(
            registry.paths_in_repository(
                &identity,
                [root.join("inside.md"), PathBuf::from("foreign.md")]
                    .iter()
                    .map(PathBuf::as_path)
            ),
            vec![root.join("inside.md")]
        );
        drop(duplicate);
        drop(owner);
    }

    #[test]
    fn conflict_claim_blocks_only_its_paths_and_releases_on_drop() {
        let root = PathBuf::from("repo");
        let identity = identity(&root);
        let registry = GitOperationRegistry::default();
        registry.register(identity.clone());
        let claim = registry
            .claim_conflict_paths(&identity, "sync-1", vec![root.join("notes").join("a.md")])
            .unwrap();

        assert_eq!(
            registry
                .try_write(&root.join("notes").join("a.md"))
                .unwrap_err(),
            AdmissionError::ConflictOwned
        );
        assert_eq!(
            registry.try_write(&root.join("notes")).unwrap_err(),
            AdmissionError::ConflictOwned,
            "a folder containing the conflicted note is guarded too"
        );
        assert!(registry.try_write(&root.join("notes").join("b.md")).is_ok());
        assert!(!registry.is_mutating(&root.join("notes").join("b.md")));
        assert!(registry.is_conflict_owned(&root.join("notes").join("a.md")));
        assert_eq!(
            registry
                .claim_conflict_paths(&identity, "sync-1", Vec::new())
                .unwrap_err(),
            AdmissionError::Busy
        );
        assert_eq!(
            registry.unregister(&identity).unwrap_err(),
            AdmissionError::Busy
        );

        drop(claim);
        assert!(registry.try_write(&root.join("notes").join("a.md")).is_ok());
        assert!(!registry.is_conflict_owned(&root.join("notes").join("a.md")));
    }

    #[test]
    fn idle_recovery_protects_paths_and_sync_but_allows_other_notes() {
        let root = PathBuf::from("repo");
        let identity = identity(&root);
        let registry = GitOperationRegistry::default();
        registry.register(identity.clone());
        let folder = root.join("notes");
        let protected = folder.join("old.md");
        let new = folder.join("新笔记.md");
        let guard = registry.begin_exclusive(&identity, "startup").unwrap();
        let claim = guard
            .claim_recovery_paths("interrupted", vec![protected.clone()])
            .unwrap();
        let second = guard
            .claim_recovery_paths("another", vec![root.join("b.md")])
            .unwrap();
        assert_eq!(
            registry.try_write(&new).unwrap_err(),
            AdmissionError::Deferred
        );
        drop(guard);
        assert!(!registry.is_mutating(&new));
        assert_eq!(
            registry.try_write(&folder).unwrap_err(),
            AdmissionError::ConflictOwned
        );
        assert_eq!(
            registry.try_write(&protected).unwrap_err(),
            AdmissionError::ConflictOwned
        );
        let read = registry.capture_read_epoch(&new).unwrap();
        assert!(registry.try_write(&new).is_ok());
        assert!(registry.read_epoch_is_current(&read));
        drop(claim);
        assert!(registry.try_write(&protected).is_ok());
        assert_eq!(
            registry.begin_exclusive(&identity, "sync").unwrap_err(),
            AdmissionError::Busy
        );
        drop(second);
        assert!(registry.begin_exclusive(&identity, "sync").is_ok());
    }

    #[test]
    fn destination_repository_blocks_a_cross_root_move_even_when_source_is_available() {
        let source_root = PathBuf::from("source-repo");
        let destination_root = PathBuf::from("destination-repo");
        let source = identity(&source_root);
        let destination = identity(&destination_root);
        let registry = GitOperationRegistry::default();
        registry.register(source);
        registry.register(destination.clone());
        let _exclusive = registry
            .begin_exclusive(&destination, "destination-sync")
            .unwrap();

        assert!(registry.try_write(&source_root.join("note.md")).is_ok());
        assert_eq!(
            registry
                .try_write(&destination_root.join("note.md"))
                .unwrap_err(),
            AdmissionError::Deferred
        );
    }
}
