use super::*;
use markion_git_sync::{
    Authentication, BackgroundFetchResult, BackgroundNotification, CancellationToken,
    ConflictManager, ExclusiveAdmission, GitCommandRunner, GitRepository, GitSyncEngine,
    JournalStore, NewFileClass, NewFileRule, OnboardingService, OperationKind, OperationPhase,
    RecoveryAssessment, RecoveryManager, RemoteTransport, RemoteUrl, RepositoryCapabilities,
    RepositoryPolicy, RepositoryState, SyncOptions, SyncOutcome, SyncPlan, SyncPolicies,
    SyncTarget, inspect_notes_attachments, repository_adoptable,
};
use std::collections::BTreeSet;
use std::time::Instant;

struct GitBufferSnapshot {
    instance: DocumentInstanceId,
    version: u64,
    path: PathBuf,
    known: Option<DiskIdentity>,
    text: String,
    dirty: bool,
}

pub(super) struct GitBufferResult {
    pub(super) instance: DocumentInstanceId,
    pub(super) version: u64,
    pub(super) previous_path: PathBuf,
    pub(super) path: PathBuf,
    pub(super) source: Option<(String, DiskIdentity)>,
}

struct GitImageSnapshot {
    path: PathBuf,
    fingerprint: Option<(u64, u128)>,
}

#[derive(Clone)]
struct GitVersionCommitRequest {
    expected_head: Option<markion_git_sync::GitObjectId>,
    selected: HashSet<PathBuf>,
    reviewed_fingerprints: HashMap<PathBuf, String>,
    message: String,
}

pub(super) struct GitImageResult {
    pub(super) previous_path: PathBuf,
    pub(super) path: PathBuf,
    pub(super) changed: bool,
}

pub(super) struct GitSyncCompletion {
    pub(super) _exclusive: ExclusiveAdmission,
    pub(super) operation: OperationKind,
    pub(super) outcome: SyncOutcome,
    pub(super) buffers: Vec<GitBufferResult>,
    pub(super) images: Vec<GitImageResult>,
    /// Absolute paths protected by a conflict or interrupted local operation.
    pub(super) protected_paths: Vec<PathBuf>,
    /// Held-back tracked changes that paused integration; empty otherwise.
    pub(super) held_back_tracked: Vec<PathBuf>,
}

enum RecoveryGuard {
    Conflict(markion_git_sync::ConflictClaim),
    Pending(markion_git_sync::ConflictClaim),
}

fn local_recovery_phase(phase: OperationPhase) -> bool {
    matches!(
        phase,
        OperationPhase::Integrating | OperationPhase::Committing | OperationPhase::Staging
    )
}

/// Assess one worktree under its startup barrier. Failing to inspect one
/// worktree must never release the claims established for a different one.
fn protect_recovery_paths(
    registry: &GitOperationRegistry,
    repository: &GitRepository,
    journal: &JournalStore,
    exclusive: &ExclusiveAdmission,
) -> Result<Vec<RecoveryGuard>, String> {
    let manager = RecoveryManager::new(repository.clone(), journal.clone());
    let _ = manager.reconcile();
    let active = journal.load().map_err(|e| e.to_string())?.active;
    let records: HashMap<_, _> = active
        .iter()
        .filter(|record| &record.identity == repository.identity())
        .map(|record| (record.operation_id.as_str(), record))
        .collect();
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let state = repository.status().map_err(|e| e.to_string())?;
    let assessments = manager
        .assess_with_state(&state)
        .map_err(|e| e.to_string())?;
    let engine = GitSyncEngine::new(repository.clone(), journal.clone(), SyncOptions::default());
    let mut guards = Vec::new();
    for assessment in assessments {
        let id = git_panel::assessment_id(&assessment);
        let Some(record) = records.get(id) else {
            continue;
        };
        match assessment {
            RecoveryAssessment::ConflictSession { .. } => {
                let paths = git_conflicts::conflict_claim_paths(repository, journal, id);
                if let Ok(claim) = registry.claim_conflict_paths(&record.identity, id, paths) {
                    guards.push(RecoveryGuard::Conflict(claim));
                }
            }
            RecoveryAssessment::OwnedStaging { .. } | RecoveryAssessment::ExternalState { .. }
                if local_recovery_phase(record.phase)
                    || record.phase == OperationPhase::Resolving =>
            {
                let paths = engine
                    .recovery_paths(record, &state.worktree)
                    .unwrap_or_else(|_| vec![record.identity.worktree_root.clone()]);
                if let Ok(claim) = exclusive.claim_recovery_paths(id, paths) {
                    guards.push(RecoveryGuard::Pending(claim));
                }
            }
            _ => {}
        }
    }
    Ok(guards)
}

/// Retires journal checkpoints whose work is already in HEAD. Holds the
/// repository exclusively so a sync cannot be mid-flight while its own
/// checkpoint is assessed; skips quietly when the repository is busy.
pub(super) fn reconcile_repository(
    registry: &GitOperationRegistry,
    repository: &GitRepository,
    journal: &JournalStore,
) -> Result<markion_git_sync::ReconcileReport, String> {
    let identity = repository.identity().clone();
    // Most refreshes have nothing to retire. Do not pause local writers or
    // invalidate their read epochs when there is no checkpoint to inspect.
    if !journal
        .load()
        .map_err(|e| e.to_string())?
        .active
        .iter()
        .any(|record| record.identity == identity)
    {
        return Ok(markion_git_sync::ReconcileReport::default());
    }
    let operation_id = format!(
        "reconcile-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let _exclusive = registry
        .begin_exclusive(&identity, &operation_id)
        .map_err(|error| error.to_string())?;
    RecoveryManager::new(repository.clone(), journal.clone())
        .reconcile()
        .map_err(|error| error.to_string())
}

#[derive(Clone, Copy)]
enum GitConflictFinalAction {
    FinishAndPush,
    FinishMerge,
    Abort,
}

#[derive(Debug, PartialEq, Eq)]
enum SyncNowRoute {
    Configured(RepositoryPolicy),
    SetupExistingRepository,
}

struct GitOnboardingSuccess {
    worktree: PathBuf,
    policy: Option<RepositoryPolicy>,
    pending_files: usize,
}

fn sync_now_route(
    policies: SyncPolicies,
    workspace_root: &Path,
    _active_tab_path: Option<&Path>,
) -> SyncNowRoute {
    policies
        .repositories
        .into_iter()
        .filter(|policy| workspace_root.starts_with(&policy.identity.worktree_root))
        .max_by_key(|policy| policy.identity.worktree_root.components().count())
        .map(SyncNowRoute::Configured)
        .unwrap_or(SyncNowRoute::SetupExistingRepository)
}

fn onboarding_route(
    workspace_root: &Path,
    repository_root: Option<&Path>,
    has_notes: bool,
    has_mixed_content: bool,
) -> (git_panel::GitOnboardingMode, bool) {
    match repository_root {
        Some(repository_root) => (
            git_panel::GitOnboardingMode::UseCurrentFolder,
            repository_root != workspace_root || has_mixed_content,
        ),
        None if has_notes => (git_panel::GitOnboardingMode::InitializeFolder, false),
        None => (git_panel::GitOnboardingMode::CloneRepository, false),
    }
}

fn has_unrelated_tracked_content(paths: &[PathBuf]) -> bool {
    paths
        .iter()
        .any(|path| !markion_git_sync::tracked_path_is_notes_like(path))
}

/// Outcome of probing an unconfigured workspace for automatic adoption of
/// the repository it lives in.
#[derive(Debug, PartialEq, Eq)]
enum RepositoryAdoption {
    Adopted {
        identity: markion_git_sync::RepositoryIdentity,
        target: SyncTarget,
    },
    NeedsSetup,
}

fn adoption_decision(
    workspace_root: &Path,
    identity: &markion_git_sync::RepositoryIdentity,
    state: &RepositoryState,
    tracked_paths: &[PathBuf],
    target: Option<&SyncTarget>,
) -> RepositoryAdoption {
    if let Some(target) = target
        && repository_adoptable(workspace_root, identity, state, tracked_paths, Some(target))
    {
        RepositoryAdoption::Adopted {
            identity: identity.clone(),
            target: target.clone(),
        }
    } else {
        RepositoryAdoption::NeedsSetup
    }
}

/// What submit should do with the entered sync address. Syntax is rejected
/// outright; a new address is probed for reachability and warned about with
/// confirmation; replacing an existing origin always needs explicit consent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RemoteSubmissionAction {
    Proceed { replace_remote: bool },
    RejectSyntax,
    NeedsProbe,
    NeedsUnreachableConfirm,
    NeedsResetConfirm,
}

fn remote_submission_decision(
    requires_remote: bool,
    existing_origin: Option<&str>,
    entered: &str,
    probe_failed: Option<bool>,
    confirmed_unreachable: bool,
    confirmed_reset: bool,
) -> RemoteSubmissionAction {
    let entered = entered.trim();
    if entered.is_empty() {
        return if requires_remote {
            RemoteSubmissionAction::RejectSyntax
        } else {
            RemoteSubmissionAction::Proceed {
                replace_remote: false,
            }
        };
    }
    if validate_user_remote(entered, Language::En).is_err() {
        return RemoteSubmissionAction::RejectSyntax;
    }
    if existing_origin.is_some_and(|existing| existing.trim() == entered) {
        return RemoteSubmissionAction::Proceed {
            replace_remote: false,
        };
    }
    let Some(probe_failed) = probe_failed else {
        return RemoteSubmissionAction::NeedsProbe;
    };
    if probe_failed && !confirmed_unreachable {
        return RemoteSubmissionAction::NeedsUnreachableConfirm;
    }
    if existing_origin.is_some() {
        if confirmed_reset {
            RemoteSubmissionAction::Proceed {
                replace_remote: true,
            }
        } else {
            RemoteSubmissionAction::NeedsResetConfirm
        }
    } else {
        RemoteSubmissionAction::Proceed {
            replace_remote: false,
        }
    }
}

fn repository_onboarding_requires_advanced(
    workspace_root: &Path,
    repository_root: &Path,
    capabilities: RepositoryCapabilities,
    tracked_paths: &[PathBuf],
) -> bool {
    repository_root != workspace_root
        || !capabilities.supports_write_sync()
        || has_unrelated_tracked_content(tracked_paths)
}

impl MarkionApp {
    pub(super) fn arm_git_background_checks(&mut self, cx: &mut Context<Self>) {
        self.poll_git_background_check(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(30))
                    .await;
                if this
                    .update(cx, |app, cx| app.poll_git_background_check(cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn poll_git_background_check(&mut self, cx: &mut Context<Self>) {
        if !self.git_preferences.background_check || self.git_ui.running.is_some() {
            self.git_background_scheduler.deactivate();
            return;
        }
        let workspace_root = self.workspace_root.clone();
        let globally_enabled = self.git_preferences.background_check;
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        let requested_workspace = workspace_root.clone();
        cx.spawn(async move |this, cx| {
            let prepared = cx
                .background_spawn({
                    let executable = executable.clone();
                    async move {
                        let policies = PolicyStore::new(default_git_sync_policy_path())
                            .load()
                            .map_err(|error| error.to_string())?;
                        let policy = policies
                            .repositories
                            .into_iter()
                            .filter(|policy| {
                                workspace_root.starts_with(&policy.identity.worktree_root)
                            })
                            .max_by_key(|policy| {
                                policy.identity.worktree_root.components().count()
                            });
                        let Some(policy) = policy else {
                            return Ok::<_, String>(None);
                        };
                        let transport = RemoteUrl::parse(policy.target.fetch_url.clone())
                            .map_err(|error| error.to_string())?
                            .transport;
                        let helper_is_noninteractive = match transport {
                            RemoteTransport::Local => true,
                            RemoteTransport::Https => {
                                Authentication::new(GitCommandRunner::new(executable))
                                    .credential_helpers(&policy.identity.worktree_root)
                                    .map_err(|error| error.to_string())?
                                    .iter()
                                    .all(|helper| helper.supports_noninteractive_use)
                            }
                            RemoteTransport::Ssh => false,
                        };
                        Ok(Some((policy, helper_is_noninteractive)))
                    }
                })
                .await;
            let Ok(prepared) = prepared else {
                return;
            };
            let Some((policy, helper_is_noninteractive)) = prepared else {
                let _ = this.update(cx, |app, _| app.git_background_scheduler.deactivate());
                return;
            };
            let started = this.update(cx, |app, _| {
                if app.workspace_root != requested_workspace
                    || !app.git_preferences.background_check
                    || app.git_ui.running.is_some()
                {
                    return None;
                }
                if app.git_background_scheduler.active_identity() != Some(&policy.identity) {
                    app.git_background_scheduler.activate(
                        policy.identity.clone(),
                        globally_enabled && policy.background_fetch,
                        helper_is_noninteractive,
                        Instant::now(),
                        true,
                    );
                }
                app.git_background_scheduler.start(Instant::now())
            });
            let Ok(Some(identity)) = started else {
                return;
            };
            let operation_id = format!(
                "background-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            );
            let result = cx
                .background_spawn({
                    let executable = executable.clone();
                    let policy = policy.clone();
                    let checked_identity = identity.clone();
                    async move {
                        let repository = GitRepository::discover(
                            GitCommandRunner::new(executable),
                            &checked_identity.worktree_root,
                        )
                        .map_err(|error| error.to_string());
                        match repository {
                            Ok(repository) if repository.identity() == &checked_identity => {
                                let data = markion::default_git_sync_data_dir();
                                GitSyncEngine::new(
                                    repository,
                                    JournalStore::new(
                                        data.join("journal.toml"),
                                        data.join("recovery"),
                                    ),
                                    SyncOptions::default(),
                                )
                                .background_check(
                                    &operation_id,
                                    &policy,
                                    &CancellationToken::new(),
                                )
                            }
                            Ok(_) => BackgroundFetchResult::ActionableError(
                                "repository identity changed".into(),
                            ),
                            Err(error) => BackgroundFetchResult::ActionableError(error),
                        }
                    }
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                let checked_at = std::time::SystemTime::now();
                let raw_result = result.clone();
                match app
                    .git_background_scheduler
                    .finish(&identity, result, Instant::now())
                {
                    BackgroundNotification::Quiet => {}
                    BackgroundNotification::Incoming { commits } => {
                        app.status = app.trf(Msg::StatusGitIncoming, &[&commits.to_string()]);
                        cx.notify();
                    }
                    BackgroundNotification::AuthenticationNeeded => {
                        app.status = t(app.language, Msg::StatusGitAuthenticationPaused).into();
                        cx.notify();
                    }
                    BackgroundNotification::ActionableError(error) => {
                        app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]);
                        cx.notify();
                    }
                }
                if matches!(
                    raw_result,
                    BackgroundFetchResult::Unchanged | BackgroundFetchResult::Incoming { .. }
                ) {
                    app.git_ui
                        .remote_checks
                        .insert(identity.worktree_root.clone(), checked_at);
                    app.git_ui
                        .remote_confirmations
                        .insert(identity.worktree_root.clone(), checked_at);
                }
                app.git_ui
                    .background_results
                    .insert(identity.clone(), raw_result);
                app.refresh_git_details(cx);
            });
        })
        .detach();
    }

    /// Background reconciliation for one repository, then a details refresh.
    pub(super) fn reconcile_git_repository(
        &mut self,
        identity: markion_git_sync::RepositoryIdentity,
        cx: &mut Context<Self>,
    ) {
        if self
            .git_ui
            .running
            .as_ref()
            .is_some_and(|(running, _, _)| running == &identity)
        {
            return;
        }
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".into());
        let registry = self.git_operations.clone();
        let journal = self.git_journal();
        cx.spawn(async move |this, cx| {
            let _ = cx
                .background_spawn(async move {
                    let repository = GitRepository::discover(
                        GitCommandRunner::new(executable),
                        &identity.worktree_root,
                    )
                    .map_err(|error| error.to_string())?;
                    if repository.identity() != &identity {
                        return Err("repository identity changed".to_string());
                    }
                    registry.register(identity);
                    reconcile_repository(&registry, &repository, &journal)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.refresh_git_details(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn arm_git_recovery(&mut self, cx: &mut Context<Self>) {
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".into());
        let registry = self.git_operations.clone();
        let journal = self.git_journal();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut guards = Vec::new();
                    let mut seen = HashSet::new();
                    let mut failed = None;
                    let active = journal.load().map_err(|e| e.to_string())?.active;
                    for checkpoint in &active {
                        if !seen.insert(checkpoint.identity.clone()) {
                            continue;
                        }
                        let repository = match GitRepository::discover(
                            GitCommandRunner::new(executable.clone()),
                            &checkpoint.identity.worktree_root,
                        ) {
                            Ok(repository) if repository.identity() == &checkpoint.identity => {
                                repository
                            }
                            _ => continue,
                        };
                        registry.register(checkpoint.identity.clone());
                        // Keep a single barrier from assessment through claim
                        // installation. Match the phase of each actual record.
                        let Ok(exclusive) =
                            registry.begin_exclusive(&checkpoint.identity, "startup-recovery")
                        else {
                            continue;
                        };
                        if exclusive.coalesced() {
                            continue;
                        }
                        match protect_recovery_paths(&registry, &repository, &journal, &exclusive) {
                            Ok(claims) => guards.extend(claims),
                            Err(error) => {
                                failed = Some(error);
                                // We cannot safely infer the affected paths. Keep
                                // this repository protected until reassessment.
                                for record in active.iter().filter(|entry| {
                                    entry.identity == checkpoint.identity
                                        && (local_recovery_phase(entry.phase)
                                            || entry.phase == OperationPhase::Resolving)
                                }) {
                                    let paths = vec![record.identity.worktree_root.clone()];
                                    if let Ok(claim) =
                                        exclusive.claim_recovery_paths(&record.operation_id, paths)
                                    {
                                        guards.push(RecoveryGuard::Pending(claim));
                                    }
                                }
                            }
                        }
                    }
                    Ok::<_, String>((guards, failed))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok((guards, failed)) => {
                        if let Some(error) = failed {
                            app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]);
                        }
                        for guard in guards {
                            match guard {
                                RecoveryGuard::Conflict(claim) => {
                                    let identity = claim.identity().clone();
                                    if app.workspace_root.starts_with(&identity.worktree_root)
                                        && app.git_conflict_admission.is_none()
                                    {
                                        app.git_conflict_admission = Some(claim);
                                    } else {
                                        app.git_ui.conflict_claims.insert(identity, claim);
                                    }
                                }
                                RecoveryGuard::Pending(claim) => {
                                    let key = (
                                        claim.identity().clone(),
                                        claim.operation_id().to_string(),
                                    );
                                    app.git_ui.recovery_guards.insert(key, claim);
                                }
                            }
                        }
                    }
                    Err(error) => app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]),
                }
                app.refresh_git_details(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn setup_git_sync(
        &mut self,
        _: &SetupGitSync,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_repository_adoption_or_onboarding(false, window, cx);
    }

    /// Probes the unconfigured workspace for an existing healthy notes
    /// repository. When one is adoptable, records the default notes policy
    /// without a setup dialog and runs the requested sync directly;
    /// otherwise falls back to the contextual onboarding surface.
    fn begin_repository_adoption_or_onboarding(
        &mut self,
        sync_after_setup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.git_ui.running.is_some() || self.git_ui.settings.is_some() {
            self.status = self.git_label(GitMsg::Busy).into();
            cx.notify();
            return;
        }
        if self.git_ui.onboarding.is_some() {
            return;
        }
        let workspace = self.workspace_root.clone();
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        let background_fetch = self.git_preferences.background_check;
        self.git_ui.onboarding_probe_generation =
            self.git_ui.onboarding_probe_generation.wrapping_add(1);
        let probe_generation = self.git_ui.onboarding_probe_generation;
        let window_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let probed_workspace = workspace.clone();
            let result = cx
                .background_spawn(async move {
                    let canonical_workspace = dunce::canonicalize(&probed_workspace)
                        .map_err(|error| error.to_string())?;
                    let service = OnboardingService::new(GitCommandRunner::new(executable));
                    let review = service
                        .connect_existing(&canonical_workspace)
                        .map_err(|error| error.to_string())?;
                    let tracked_paths = review
                        .repository
                        .tracked_paths()
                        .map_err(|error| error.to_string())?;
                    let identity = review.repository.identity().clone();
                    Ok::<_, String>(adoption_decision(
                        &canonical_workspace,
                        &identity,
                        &review.state,
                        &tracked_paths,
                        review.target.as_ref(),
                    ))
                })
                .await;
            let _ = window_handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |app, cx| {
                    if app.workspace_root != workspace
                        || app.git_ui.onboarding_probe_generation != probe_generation
                    {
                        return;
                    }
                    match result {
                        Ok(RepositoryAdoption::Adopted { identity, target }) => {
                            let policy =
                                default_notes_policy(identity.clone(), target, background_fetch);
                            let store = PolicyStore::new(default_git_sync_policy_path());
                            if let Err(error) =
                                store.update(|policies| policies.upsert(policy.clone()))
                            {
                                app.status =
                                    app.trf(Msg::StatusGitSyncFailed, &[&error.to_string()]);
                                cx.notify();
                                return;
                            }
                            app.start_git_sync(policy, store, cx);
                            let name = identity
                                .worktree_root
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| identity.worktree_root.display().to_string());
                            app.status =
                                git_tf(app.language, GitMsg::AdoptedRepository, &[&name]).into();
                            cx.notify();
                        }
                        _ => app.open_git_onboarding(sync_after_setup, window, cx),
                    }
                });
            });
        })
        .detach();
    }

    fn open_git_onboarding(
        &mut self,
        sync_after_setup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.git_ui.running.is_some() || self.git_ui.settings.is_some() {
            self.status = self.git_label(GitMsg::Busy).into();
            cx.notify();
            return;
        }
        let current_repository_root = self
            .workspace_root
            .ancestors()
            .find(|directory| directory.join(".git").exists())
            .map(Path::to_path_buf);
        let current_folder_has_notes = self
            .file_tree
            .as_ref()
            .is_some_and(|tree| tree.entries.iter().any(|entry| entry.file_kind.is_some()))
            || self.tabs.iter().any(|tab| {
                tab.path().is_some_and(|path| {
                    path.starts_with(&self.workspace_root) && NewFileClass::classify(path).is_some()
                })
            });
        let repository_probe_required = current_repository_root.is_some();
        // Until the complete tracked inventory has been read in the
        // background, an existing repository stays behind the safe advanced
        // gate. The probe may relax that gate for a dedicated notes repo.
        let (mode, mut advanced_required) = onboarding_route(
            &self.workspace_root,
            current_repository_root.as_deref(),
            current_folder_has_notes,
            repository_probe_required,
        );
        if repository_probe_required {
            advanced_required = true;
        }
        self.git_ui.onboarding_probe_generation =
            self.git_ui.onboarding_probe_generation.wrapping_add(1);
        let probe_generation = self.git_ui.onboarding_probe_generation;
        self.git_ui.onboarding = Some(git_panel::GitOnboarding {
            mode,
            fields: [
                SearchFieldState::default(),
                SearchFieldState::default(),
                SearchFieldState::new(if mode == git_panel::GitOnboardingMode::InitializeFolder {
                    "main"
                } else {
                    ""
                }),
                SearchFieldState::default(),
                SearchFieldState::default(),
            ],
            repository_root: current_repository_root.clone(),
            advanced: advanced_required,
            advanced_required,
            destination_edited: false,
            sync_after_setup,
            busy: repository_probe_required,
            cancellation: None,
            error: None,
            existing_origin: None,
            remote_probe_failed: None,
            confirm_unreachable: None,
            confirmed_unreachable: false,
            confirm_remote_reset: None,
            confirmed_reset: false,
        });
        self.search_visible = false;
        self.search_control_focus = None;
        self.search_focus = Some(SearchField::GitSetup(0));
        self.active_menu = None;
        self.git_ui.center_open = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();

        if !repository_probe_required {
            return;
        }

        let workspace = self.workspace_root.clone();
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        cx.spawn(async move |this, cx| {
            let probed_workspace = workspace.clone();
            let result = cx
                .background_spawn(async move {
                    let canonical_workspace = dunce::canonicalize(&probed_workspace)
                        .map_err(|error| error.to_string())?;
                    let runner = GitCommandRunner::new(executable);
                    let repository = GitRepository::discover(runner.clone(), &canonical_workspace)
                        .map_err(|error| error.to_string())?;
                    let capabilities = repository
                        .capabilities()
                        .map_err(|error| error.to_string())?;
                    let tracked_paths = repository
                        .tracked_paths()
                        .map_err(|error| error.to_string())?;
                    let existing_origin = OnboardingService::new(runner)
                        .origin_url(&repository, &CancellationToken::new())
                        .map_err(|error| error.to_string())?;
                    let repository_root = repository.identity().worktree_root.clone();
                    Ok::<_, String>((
                        repository_root.clone(),
                        repository_onboarding_requires_advanced(
                            &canonical_workspace,
                            &repository_root,
                            capabilities,
                            &tracked_paths,
                        ),
                        existing_origin,
                    ))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.workspace_root != workspace
                    || app.git_ui.onboarding_probe_generation != probe_generation
                {
                    return;
                }
                let Some(setup) = &mut app.git_ui.onboarding else {
                    return;
                };
                setup.busy = false;
                match result {
                    Ok((repository_root, advanced_required, existing_origin)) => {
                        setup.mode = git_panel::GitOnboardingMode::UseCurrentFolder;
                        setup.repository_root = Some(repository_root);
                        setup.advanced_required = advanced_required;
                        setup.advanced = advanced_required;
                        setup.existing_origin = existing_origin;
                        setup.error = None;
                    }
                    Err(error) => {
                        setup.advanced_required = true;
                        setup.advanced = true;
                        setup.error = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn set_git_onboarding_mode(
        &mut self,
        mode: git_panel::GitOnboardingMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(setup) = &mut self.git_ui.onboarding else {
            return;
        };
        if setup.busy {
            return;
        }
        let previous = setup.mode;
        setup.mode = mode;
        setup.error = None;
        if mode == git_panel::GitOnboardingMode::InitializeFolder
            && setup.fields[2].buffer.trim().is_empty()
        {
            setup.fields[2].set_text("main");
        } else if mode == git_panel::GitOnboardingMode::CloneRepository
            && previous == git_panel::GitOnboardingMode::InitializeFolder
            && setup.fields[2].buffer == "main"
        {
            setup.fields[2].set_text("");
        }
        self.search_focus = Some(SearchField::GitSetup(0));
        window.focus(&self.focus_handle, cx);
        self.update_git_onboarding_defaults(0);
        cx.notify();
    }

    pub(super) fn update_git_onboarding_defaults(&mut self, changed_field: usize) {
        if changed_field == 0 {
            // Editing the sync address invalidates any pending probe result
            // and confirmation for the previously entered address.
            if let Some(setup) = &mut self.git_ui.onboarding {
                setup.remote_probe_failed = None;
                setup.confirmed_unreachable = false;
                setup.confirmed_reset = false;
                setup.confirm_unreachable = None;
                setup.confirm_remote_reset = None;
            }
        }
        if changed_field == 1 {
            if let Some(setup) = &mut self.git_ui.onboarding {
                setup.destination_edited = true;
            }
            return;
        }
        let Some(setup) = &self.git_ui.onboarding else {
            return;
        };
        if changed_field != 0
            || setup.mode != git_panel::GitOnboardingMode::CloneRepository
            || setup.destination_edited
        {
            return;
        }
        let remote = setup.fields[0].buffer.clone();
        let suggested = suggested_clone_destination(&self.workspace_root, &remote)
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        if let Some(setup) = &mut self.git_ui.onboarding {
            setup.fields[1].set_text(suggested);
        }
    }

    pub(super) fn toggle_git_onboarding_advanced(&mut self, cx: &mut Context<Self>) {
        if let Some(setup) = &mut self.git_ui.onboarding
            && !setup.busy
            && !setup.advanced_required
        {
            setup.advanced = !setup.advanced;
            cx.notify();
        }
    }

    pub(super) fn cancel_git_onboarding(&mut self, cx: &mut Context<Self>) {
        let Some(setup) = &mut self.git_ui.onboarding else {
            return;
        };
        if let Some(cancellation) = &setup.cancellation {
            cancellation.cancel();
            setup.error = None;
            self.status = t(self.language, Msg::StatusCanceled).into();
        } else {
            self.git_ui.onboarding = None;
            self.search_focus = None;
            self.status = t(self.language, Msg::StatusCanceled).into();
        }
        cx.notify();
    }

    pub(super) fn submit_git_onboarding(&mut self, cx: &mut Context<Self>) {
        let Some(setup) = &self.git_ui.onboarding else {
            return;
        };
        if setup.busy || self.git_ui.running.is_some() {
            return;
        }
        if setup.mode == git_panel::GitOnboardingMode::InitializeFolder
            && self.tabs.iter().any(|tab| {
                tab.is_dirty()
                    && tab
                        .path()
                        .is_some_and(|path| path.starts_with(&self.workspace_root))
            })
        {
            let error = self.git_label(GitMsg::SaveFirst).to_string();
            if let Some(setup) = &mut self.git_ui.onboarding {
                setup.error = Some(error);
            }
            cx.notify();
            return;
        }
        let mode = setup.mode;
        let remote = setup.fields[0].buffer.trim().to_string();
        let author_name = setup.fields[3].buffer.trim().to_string();
        let author_email = setup.fields[4].buffer.trim().to_string();
        if author_name.is_empty() != author_email.is_empty() {
            let error = self.git_label(GitMsg::SetupAuthorPair).to_string();
            if let Some(setup) = &mut self.git_ui.onboarding {
                setup.advanced = true;
                setup.error = Some(error);
            }
            cx.notify();
            return;
        }
        let requires_remote = matches!(
            mode,
            git_panel::GitOnboardingMode::CloneRepository
                | git_panel::GitOnboardingMode::InitializeFolder
        );
        let existing_origin = setup.existing_origin.clone();
        let decision = remote_submission_decision(
            requires_remote,
            existing_origin.as_deref(),
            &remote,
            setup.remote_probe_failed,
            setup.confirmed_unreachable,
            setup.confirmed_reset,
        );
        match decision {
            RemoteSubmissionAction::RejectSyntax => {
                let error = self.git_label(GitMsg::SetupRemoteHelp).to_string();
                if let Some(setup) = &mut self.git_ui.onboarding {
                    setup.error = Some(error);
                }
                cx.notify();
            }
            RemoteSubmissionAction::NeedsProbe => {
                let executable = self
                    .git_preferences
                    .executable
                    .clone()
                    .unwrap_or_else(|| "git".to_string());
                let workspace_root = self.workspace_root.clone();
                let probed_remote = remote;
                let cancellation = CancellationToken::new();
                if let Some(setup) = &mut self.git_ui.onboarding {
                    setup.busy = true;
                    setup.error = None;
                    setup.cancellation = Some(cancellation.clone());
                }
                cx.notify();
                cx.spawn(async move |this, cx| {
                    let probed_address = probed_remote.clone();
                    let failed = cx
                        .background_spawn(async move {
                            OnboardingService::new(GitCommandRunner::new(executable))
                                .with_foreground_credentials()
                                .probe_remote(&probed_address, &workspace_root, &cancellation)
                                .is_err()
                        })
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        let Some(setup) = &mut app.git_ui.onboarding else {
                            return;
                        };
                        setup.busy = false;
                        setup.cancellation = None;
                        // A result for an address the user already edited
                        // away is discarded; the new address probes on
                        // resubmit.
                        if setup.fields[0].buffer.trim() == probed_remote {
                            setup.remote_probe_failed = Some(failed);
                            app.submit_git_onboarding(cx);
                        } else {
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            RemoteSubmissionAction::NeedsUnreachableConfirm => {
                if let Some(setup) = &mut self.git_ui.onboarding {
                    setup.error = None;
                    setup.confirm_unreachable = Some(remote);
                }
                cx.notify();
            }
            RemoteSubmissionAction::NeedsResetConfirm => {
                if let Some(setup) = &mut self.git_ui.onboarding {
                    setup.error = None;
                    setup.confirm_remote_reset =
                        Some((existing_origin.unwrap_or_default(), remote));
                }
                cx.notify();
            }
            RemoteSubmissionAction::Proceed { replace_remote } => {
                self.launch_git_onboarding(replace_remote, cx);
            }
        }
    }

    /// Resolves an inline remote prompt (unreachable address or address
    /// reset): acceptance sets the corresponding confirmation flag and
    /// resubmits; rejection dismisses the prompt without changes.
    pub(super) fn resolve_git_onboarding_remote_prompt(
        &mut self,
        prompt: git_panel::GitRemotePrompt,
        accepted: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(setup) = &mut self.git_ui.onboarding else {
            return;
        };
        match prompt {
            git_panel::GitRemotePrompt::Unreachable => {
                setup.confirm_unreachable = None;
                if accepted {
                    setup.confirmed_unreachable = true;
                }
            }
            git_panel::GitRemotePrompt::Reset => {
                setup.confirm_remote_reset = None;
                if accepted {
                    setup.confirmed_reset = true;
                }
            }
        }
        cx.notify();
        if accepted {
            self.submit_git_onboarding(cx);
        }
    }

    fn launch_git_onboarding(&mut self, replace_remote: bool, cx: &mut Context<Self>) {
        let Some(setup) = &self.git_ui.onboarding else {
            return;
        };
        let mode = setup.mode;
        let remote = setup.fields[0].buffer.trim().to_string();
        let destination = setup.fields[1].buffer.trim().to_string();
        let branch = setup.fields[2].buffer.trim().to_string();
        let author_name = setup.fields[3].buffer.trim().to_string();
        let author_email = setup.fields[4].buffer.trim().to_string();
        let sync_after_setup = setup.sync_after_setup;
        let workspace_root = self.workspace_root.clone();
        let clone_destination = if mode == git_panel::GitOnboardingMode::CloneRepository {
            resolve_clone_destination(&workspace_root, &remote, &destination, self.language)
        } else {
            Ok(workspace_root.clone())
        };
        let clone_destination = match clone_destination {
            Ok(destination) => destination,
            Err(error) => {
                if let Some(setup) = &mut self.git_ui.onboarding {
                    setup.error = Some(error);
                }
                cx.notify();
                return;
            }
        };
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        let background_fetch = self.git_preferences.background_check;
        let language = self.language;
        let cancellation = CancellationToken::new();
        if let Some(setup) = &mut self.git_ui.onboarding {
            setup.busy = true;
            setup.error = None;
            setup.cancellation = Some(cancellation.clone());
        }
        self.status = t(self.language, Msg::StatusGitSyncRunning).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    run_git_onboarding(
                        executable,
                        language,
                        mode,
                        workspace_root,
                        clone_destination,
                        remote,
                        branch,
                        author_name,
                        author_email,
                        background_fetch,
                        replace_remote,
                        cancellation,
                    )
                })
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(success) => {
                    app.git_ui.onboarding = None;
                    app.search_focus = None;
                    if app.workspace_root != success.worktree {
                        app.switch_to_workspace(success.worktree.clone(), cx);
                    }
                    if let Some(policy) = success.policy {
                        app.git_operations.register(policy.identity.clone());
                        let root = policy.identity.worktree_root.display().to_string();
                        if sync_after_setup {
                            app.start_git_sync(
                                policy,
                                PolicyStore::new(default_git_sync_policy_path()),
                                cx,
                            );
                        } else {
                            app.status = app.trf(Msg::StatusGitSyncConfigured, &[&root]);
                            app.refresh_git_details(cx);
                        }
                    } else {
                        app.status = app.git_label(GitMsg::FirstPublicationPending).into();
                        app.refresh_git_details(cx);
                    }
                    let _ = success.pending_files;
                    cx.notify();
                }
                Err(error) => {
                    if let Some(setup) = &mut app.git_ui.onboarding {
                        setup.busy = false;
                        setup.cancellation = None;
                        setup.error = Some(error.clone());
                    }
                    app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]);
                    app.refresh_git_details(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn secondary_git_operation(
        &mut self,
        operation: markion_git_sync::OperationKind,
        cx: &mut Context<Self>,
    ) {
        let store = PolicyStore::new(default_git_sync_policy_path());
        match store.load() {
            Ok(policies) => match sync_now_route(policies, &self.workspace_root, None) {
                SyncNowRoute::Configured(policy) => {
                    self.start_git_operation(policy, store, operation, cx)
                }
                _ => {
                    self.status = t(self.language, Msg::StatusGitSyncNotConfigured).into();
                    cx.notify();
                }
            },
            Err(error) => {
                self.status = self.trf(Msg::StatusGitSyncFailed, &[&error.to_string()]);
                cx.notify();
            }
        }
    }

    pub(super) fn commit_locally(
        &mut self,
        _: &CommitLocally,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.secondary_git_operation(markion_git_sync::OperationKind::CommitLocally, cx);
    }

    pub(super) fn check_remote(&mut self, _: &CheckRemote, _: &mut Window, cx: &mut Context<Self>) {
        self.secondary_git_operation(markion_git_sync::OperationKind::CheckRemote, cx);
    }

    pub(super) fn pull_updates(&mut self, _: &PullUpdates, _: &mut Window, cx: &mut Context<Self>) {
        self.secondary_git_operation(markion_git_sync::OperationKind::PullUpdates, cx);
    }

    pub(super) fn push_commits(&mut self, _: &PushCommits, _: &mut Window, cx: &mut Context<Self>) {
        self.secondary_git_operation(markion_git_sync::OperationKind::PushCommits, cx);
    }

    pub(super) fn sync_now(&mut self, _: &SyncNow, window: &mut Window, cx: &mut Context<Self>) {
        let store = PolicyStore::new(default_git_sync_policy_path());
        let policies = match store.load() {
            Ok(policies) => policies,
            Err(error) => {
                self.status = self.trf(Msg::StatusGitSyncFailed, &[&error.to_string()]);
                cx.notify();
                return;
            }
        };
        let active_tab_path = self.active_tab().path().map(Path::to_path_buf);
        let policy =
            match sync_now_route(policies, &self.workspace_root, active_tab_path.as_deref()) {
                SyncNowRoute::Configured(policy) => policy,
                SyncNowRoute::SetupExistingRepository => {
                    self.begin_repository_adoption_or_onboarding(true, window, cx);
                    return;
                }
            };
        self.start_git_sync(policy, store, cx);
    }

    pub(super) fn start_git_sync(
        &mut self,
        policy: RepositoryPolicy,
        store: PolicyStore,
        cx: &mut Context<Self>,
    ) {
        self.start_git_operation(policy, store, markion_git_sync::OperationKind::SyncNow, cx);
    }

    pub(super) fn create_local_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.git_ui.running.is_some() {
            self.status = self.git_label(GitMsg::Busy).into();
            cx.notify();
            return;
        }
        let Some(details) = self.git_ui.snapshot.as_ref() else {
            return;
        };
        let Some(policy) = details.policy.clone() else {
            self.status = t(self.language, Msg::StatusGitSyncNotConfigured).into();
            cx.notify();
            return;
        };
        let Some(draft) = self.git_ui.commit_draft.as_ref() else {
            return;
        };
        if draft.message.buffer.trim().is_empty() || draft.selected.is_empty() {
            self.status = self.git_label(GitMsg::VersionInputRequired).into();
            cx.notify();
            return;
        }
        if draft.identity != details.identity || draft.expected_head != details.state.head {
            self.status = self.git_label(GitMsg::VersionDraftStale).into();
            cx.notify();
            return;
        }
        let available = git_panel::committable_paths(details);
        if !draft.selected.iter().all(|path| available.contains(path)) {
            self.status = self.git_label(GitMsg::VersionDraftStale).into();
            cx.notify();
            return;
        }
        let request = GitVersionCommitRequest {
            expected_head: draft.expected_head.clone(),
            selected: draft.selected.clone(),
            reviewed_fingerprints: draft.reviewed_fingerprints.clone(),
            message: draft.message.buffer.trim().to_string(),
        };
        self.search_focus = None;
        window.focus(&self.focus_handle, cx);
        self.start_git_operation_inner(
            policy,
            PolicyStore::new(default_git_sync_policy_path()),
            markion_git_sync::OperationKind::CommitLocally,
            Some(request),
            cx,
        );
    }

    fn start_git_operation(
        &mut self,
        policy: RepositoryPolicy,
        store: PolicyStore,
        operation: markion_git_sync::OperationKind,
        cx: &mut Context<Self>,
    ) {
        self.start_git_operation_inner(policy, store, operation, None, cx);
    }

    fn start_git_operation_inner(
        &mut self,
        policy: RepositoryPolicy,
        store: PolicyStore,
        operation: markion_git_sync::OperationKind,
        version_request: Option<GitVersionCommitRequest>,
        cx: &mut Context<Self>,
    ) {
        use markion_git_sync::OperationKind;
        if self.git_ui.running.is_some() || self.git_ui.settings.is_some() {
            self.status = self.git_label(GitMsg::Busy).into();
            cx.notify();
            return;
        }
        let captures_content = matches!(
            operation,
            OperationKind::SyncNow | OperationKind::CommitLocally
        );
        if operation == OperationKind::PullUpdates
            && self.tabs.iter().any(|tab| {
                tab.is_dirty()
                    && tab
                        .path()
                        .is_some_and(|path| path.starts_with(&policy.identity.worktree_root))
            })
        {
            self.status = self.git_label(GitMsg::SaveFirst).into();
            cx.notify();
            return;
        }
        if captures_content
            && self.tabs.iter().any(|tab| {
                tab.path().is_some_and(|path| {
                    path.starts_with(&policy.identity.worktree_root)
                        && version_request.as_ref().is_none_or(|request| {
                            path.strip_prefix(&policy.identity.worktree_root)
                                .is_ok_and(|relative| request.selected.contains(relative))
                        })
                        && tab.external_conflict.is_some()
                })
            })
        {
            self.status = self.trf(
                Msg::StatusGitSyncFailed,
                &["resolve disk conflicts before synchronizing"],
            );
            cx.notify();
            return;
        }
        self.git_operations.register(policy.identity.clone());
        let buffers = self
            .tabs
            .iter()
            .filter_map(|tab| {
                let tab = tab.document_tab()?;
                let path = tab.document.path()?.to_path_buf();
                path.starts_with(&policy.identity.worktree_root)
                    .then(|| GitBufferSnapshot {
                        instance: tab.document.instance_id(),
                        version: tab.document.version(),
                        path,
                        known: tab.document.disk_identity().cloned(),
                        text: tab.document.text().to_string(),
                        dirty: tab.document.is_dirty(),
                    })
            })
            .collect::<Vec<_>>();
        let images = self
            .tabs
            .iter()
            .filter(|tab| tab.is_image())
            .filter_map(|tab| {
                let path = tab.path()?.to_path_buf();
                path.starts_with(&policy.identity.worktree_root)
                    .then(|| GitImageSnapshot {
                        fingerprint: file_fingerprint(&path),
                        path,
                    })
            })
            .collect::<Vec<_>>();
        let generation = self.git_operations.content_generation(&policy.identity);
        let registry = self.git_operations.clone();
        let phase = self.git_ui.phase.clone();
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        let identity = policy.identity.clone();
        let cancellation = CancellationToken::new();
        let authored_version = version_request.is_some();
        self.git_ui.retry_operation = None;
        self.git_ui.running = Some((identity.clone(), operation, cancellation.clone()));
        self.status = git_panel::git_operation_label(self.language, operation).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    run_git_operation(
                        registry,
                        store,
                        executable,
                        policy,
                        buffers,
                        images,
                        operation,
                        cancellation,
                        generation,
                        phase,
                        version_request,
                    )
                })
                .await;
            let pending_exit = this
                .update(cx, |app, cx| {
                    app.git_ui.running = None;
                    *app.git_ui.phase.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    let visible = app.workspace_root.starts_with(&identity.worktree_root);
                    let previous_status = app.status.clone();
                    match result {
                        Ok(completion) => {
                            app.git_ui.retry_operation =
                                sync_outcome_needs_authentication(&completion.outcome)
                                    .then(|| (identity.clone(), operation));
                            if authored_version
                                && let SyncOutcome::CommittedLocally { commit } =
                                    &completion.outcome
                                && let Some(draft) = &mut app.git_ui.commit_draft
                                && draft.identity == identity
                            {
                                draft.expected_head = Some(commit.clone());
                                draft.selected.clear();
                                draft.message.set_text("");
                            }
                            app.apply_git_sync_completion(completion, cx);
                        }
                        Err(error) => {
                            app.git_ui.retry_operation = authentication_message(&error)
                                .then(|| (identity.clone(), operation));
                            app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]);
                        }
                    }
                    app.git_ui
                        .reports
                        .insert(identity.worktree_root.clone(), app.status.to_string());
                    if !visible {
                        app.status = previous_status;
                    }
                    app.refresh_git_details(cx);
                    cx.notify();
                    app.git_ui.pending_exit.take()
                })
                .ok()
                .flatten();
            if let Some((handle, kind)) = pending_exit {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| app.begin_unsaved_exit(window, cx, kind));
                });
            }
        })
        .detach();
    }

    pub(super) fn retry_git_operation(&mut self, cx: &mut Context<Self>) {
        let Some((identity, operation)) = self.git_ui.retry_operation.take() else {
            return;
        };
        let store = PolicyStore::new(default_git_sync_policy_path());
        match store.load() {
            Ok(policies) => {
                let Some(policy) = policies
                    .repositories
                    .into_iter()
                    .find(|policy| policy.identity == identity)
                else {
                    self.status = t(self.language, Msg::StatusGitSyncNotConfigured).into();
                    cx.notify();
                    return;
                };
                self.start_git_operation(policy, store, operation, cx);
            }
            Err(error) => {
                self.status = self.trf(Msg::StatusGitSyncFailed, &[&error.to_string()]);
                cx.notify();
            }
        }
    }

    pub(super) fn finish_git_conflict(
        &mut self,
        _: &ResolveGitConflict,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(admission) = self.git_conflict_admission.take() else {
            self.status = self.trf(
                Msg::StatusGitSyncFailed,
                &["there is no Markion-owned conflict session"],
            );
            cx.notify();
            return;
        };
        let identity = admission.identity().clone();
        let operation_id = admission.operation_id().to_string();
        let registry = self.git_operations.clone();
        let store = PolicyStore::new(default_git_sync_policy_path());
        let policy = store
            .load()
            .ok()
            .and_then(|policies| {
                policies
                    .repositories
                    .into_iter()
                    .find(|policy| policy.identity == identity)
            })
            .or_else(|| {
                git_panel::journal()
                    .load()
                    .ok()?
                    .active
                    .into_iter()
                    .find(|entry| entry.operation_id == operation_id)
                    .and_then(git_panel::recovery_policy)
            });
        let Some(policy) = policy else {
            self.git_conflict_admission = Some(admission);
            self.status = self.git_label(GitMsg::Recovery).into();
            cx.notify();
            return;
        };
        let buffers = self
            .tabs
            .iter()
            .filter_map(|tab| {
                let tab = tab.document_tab()?;
                let path = tab.document.path()?.to_path_buf();
                path.starts_with(&identity.worktree_root)
                    .then(|| GitBufferSnapshot {
                        instance: tab.document.instance_id(),
                        version: tab.document.version(),
                        path,
                        known: tab.document.disk_identity().cloned(),
                        text: tab.document.text().to_string(),
                        dirty: tab.document.is_dirty(),
                    })
            })
            .collect::<Vec<_>>();
        let images = self
            .tabs
            .iter()
            .filter(|tab| tab.is_image())
            .filter_map(|tab| {
                let path = tab.path()?.to_path_buf();
                path.starts_with(&identity.worktree_root)
                    .then(|| GitImageSnapshot {
                        fingerprint: file_fingerprint(&path),
                        path,
                    })
            })
            .collect::<Vec<_>>();
        let executable = self
            .git_preferences
            .executable
            .clone()
            .unwrap_or_else(|| "git".to_string());
        let language = self.language;
        let window_handle = window.window_handle();
        self.status = t(language, Msg::ItemGitResolveConflict).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let mut admission = Some(admission);
            let prepared = cx
                .background_spawn({
                    let executable = executable.clone();
                    let identity = identity.clone();
                    let operation_id = operation_id.clone();
                    async move {
                        let repository = GitRepository::discover(
                            GitCommandRunner::new(executable),
                            &identity.worktree_root,
                        )
                        .map_err(|error| {
                            git_conflicts::ConflictOpenError::Failed(error.to_string())
                        })?;
                        if repository.identity() != &identity {
                            return Err("repository identity changed".into());
                        }
                        let data = markion::default_git_sync_data_dir();
                        let manager = ConflictManager::new(
                            repository,
                            JournalStore::new(data.join("journal.toml"), data.join("recovery")),
                        );
                        let session = manager
                            .restore_session(&operation_id, &CancellationToken::new())
                            .map_err(|error| match error {
                                markion_git_sync::ConflictError::StaleSession => {
                                    git_conflicts::ConflictOpenError::Stale
                                }
                                error => {
                                    git_conflicts::ConflictOpenError::Failed(error.to_string())
                                }
                            })?;
                        Ok::<_, git_conflicts::ConflictOpenError>((manager, session))
                    }
                })
                .await;
            let (manager, session) = match prepared {
                Ok(prepared) => prepared,
                Err(git_conflicts::ConflictOpenError::Stale) => {
                    drop(admission.take());
                    let _ = this.update(cx, |app, cx| {
                        app.release_stale_git_conflict(&identity, cx);
                    });
                    return;
                }
                Err(git_conflicts::ConflictOpenError::Failed(error)) => {
                    let _ = this.update(cx, |app, cx| {
                        app.git_conflict_admission = admission.take();
                        app.status = app.trf(Msg::StatusGitSyncFailed, &[&error]);
                        cx.notify();
                    });
                    return;
                }
            };

            let prompt = cx.update_window(window_handle, |_, window, cx| {
                window.prompt(
                    PromptLevel::Warning,
                    t(language, Msg::ItemGitResolveConflict),
                    None,
                    &[
                        PromptButton::ok(t(language, Msg::DialogButtonFinishAndPush)),
                        PromptButton::new(t(language, Msg::DialogButtonFinishMerge)),
                        PromptButton::new(t(language, Msg::DialogButtonAbortMerge)),
                        PromptButton::cancel(t(language, Msg::DialogButtonCancel)),
                    ],
                    cx,
                )
            });
            let action = match prompt {
                Ok(prompt) => match prompt.await {
                    Ok(0) => Some(GitConflictFinalAction::FinishAndPush),
                    Ok(1) => Some(GitConflictFinalAction::FinishMerge),
                    Ok(2) => Some(GitConflictFinalAction::Abort),
                    _ => None,
                },
                Err(_) => None,
            };
            let Some(action) = action else {
                let _ = this.update(cx, |app, cx| {
                    app.git_conflict_admission = admission.take();
                    app.status = t(app.language, Msg::StatusCanceled).into();
                    cx.notify();
                });
                return;
            };

            let cancellation = CancellationToken::new();
            let _ = this.update(cx, |app, cx| {
                app.git_ui.running = Some((
                    identity.clone(),
                    markion_git_sync::OperationKind::ResolveConflict,
                    cancellation.clone(),
                ));
                cx.notify();
            });
            let finalization = cx
                .background_spawn({
                    let manager = manager.clone();
                    let session = session.clone();
                    let target = policy.target.clone();
                    let identity = identity.clone();
                    let store = store.clone();
                    let registry = registry.clone();
                    let finish_id = format!("{operation_id}-finish");
                    async move {
                        // Only the Git mutation itself needs the whole
                        // repository; the conflict claim covers the rest.
                        let exclusive = registry.begin_exclusive(&identity, &finish_id).ok();
                        let stale = |error: &markion_git_sync::ConflictError| {
                            matches!(error, markion_git_sync::ConflictError::StaleSession)
                        };
                        let result: Result<(), (bool, String)> = if exclusive.is_none() {
                            Err((false, "another Git operation owns this repository".into()))
                        } else {
                            match action {
                                GitConflictFinalAction::FinishAndPush => manager
                                    .finish_and_push(&session, &target, &cancellation)
                                    .map_err(|error| (stale(&error), error.to_string()))
                                    .and_then(|commit| {
                                        store
                                            .update(|policies| {
                                                if let Some(policy) = policies
                                                    .repositories
                                                    .iter_mut()
                                                    .find(|policy| policy.identity == identity)
                                                {
                                                    policy.last_confirmed_remote =
                                                        Some(commit.clone());
                                                }
                                            })
                                            .map(|_| ())
                                            .map_err(|error| (false, error.to_string()))
                                    }),
                                GitConflictFinalAction::FinishMerge => manager
                                    .finish_merge(&session, &cancellation)
                                    .map(|_| ())
                                    .map_err(|error| (stale(&error), error.to_string())),
                                GitConflictFinalAction::Abort => manager
                                    .abort(&session, &cancellation)
                                    .map_err(|error| (stale(&error), error.to_string())),
                            }
                        };
                        let merge_active = identity.git_dir.join("MERGE_HEAD").is_file();
                        let buffers = buffers
                            .into_iter()
                            .map(|buffer| GitBufferResult {
                                instance: buffer.instance,
                                version: buffer.version,
                                source: read_document_source(&buffer.path).ok(),
                                previous_path: buffer.path.clone(),
                                path: buffer.path,
                            })
                            .collect::<Vec<_>>();
                        let images = images
                            .into_iter()
                            .map(|image| GitImageResult {
                                changed: file_fingerprint(&image.path) != image.fingerprint,
                                previous_path: image.path.clone(),
                                path: image.path,
                            })
                            .collect::<Vec<_>>();
                        (result, merge_active, buffers, images, exclusive)
                    }
                })
                .await;
            let (result, merge_active, buffers, images, exclusive) = finalization;
            let _ = this.update(cx, |app, cx| {
                app.git_ui.running = None;
                app.resume_pending_git_exit(cx);
                if let Err((true, _)) = &result {
                    drop(exclusive);
                    drop(admission.take());
                    app.release_stale_git_conflict(&identity, cx);
                    return;
                }
                let exclusive = match (exclusive, &result) {
                    (Some(exclusive), Ok(())) => exclusive,
                    (Some(exclusive), Err(_)) if !merge_active => exclusive,
                    (_, result) => {
                        app.git_conflict_admission = admission.take();
                        let reason = result
                            .as_ref()
                            .err()
                            .map(|(_, reason)| reason.clone())
                            .unwrap_or_default();
                        app.status = app.trf(Msg::StatusGitSyncFailed, &[&reason]);
                        cx.notify();
                        return;
                    }
                };
                drop(admission.take());
                let outcome = match result {
                    Ok(()) => SyncOutcome::UpToDate,
                    Err((_, reason)) => SyncOutcome::NeedsAttention {
                        phase: markion_git_sync::OperationPhase::Pushing,
                        reason,
                    },
                };
                app.apply_git_sync_completion(
                    GitSyncCompletion {
                        _exclusive: exclusive,
                        operation: OperationKind::ResolveConflict,
                        outcome,
                        buffers,
                        images,
                        protected_paths: Vec::new(),
                        held_back_tracked: Vec::new(),
                    },
                    cx,
                );
                if matches!(action, GitConflictFinalAction::Abort) {
                    app.status = t(app.language, Msg::StatusCanceled).into();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn apply_git_sync_completion(
        &mut self,
        completion: GitSyncCompletion,
        cx: &mut Context<Self>,
    ) {
        let GitSyncCompletion {
            _exclusive: exclusive,
            operation,
            outcome,
            buffers,
            images,
            protected_paths,
            held_back_tracked,
        } = completion;
        let conflict_active = matches!(
            &outcome,
            SyncOutcome::NeedsAttention {
                phase: markion_git_sync::OperationPhase::Resolving,
                ..
            }
        );
        let local_recovery = matches!(
            &outcome,
            SyncOutcome::NeedsAttention { phase, .. } if local_recovery_phase(*phase)
        );
        for result in buffers {
            let Some(index) = self.tabs.iter().position(|tab| {
                tab.document_tab()
                    .is_some_and(|tab| tab.document.instance_id() == result.instance)
            }) else {
                continue;
            };
            let tab = &mut self.tabs[index];
            if tab.document.version() != result.version
                || tab.document.path() != Some(result.previous_path.as_path())
            {
                continue;
            }
            if result.path != result.previous_path {
                match result.source {
                    Some((text, identity)) => {
                        if tab
                            .document
                            .apply_external_move_checked(
                                result.instance,
                                result.version,
                                result.path,
                                text,
                                identity,
                            )
                            .is_ok()
                        {
                            tab.external_conflict = None;
                            tab.undo_stack.clear();
                            tab.redo_stack.clear();
                            tab.reset_preview_list();
                        }
                    }
                    None => tab.external_conflict = Some(DiskState::Missing),
                }
                continue;
            }
            match result.source {
                Some((text, identity)) if text == tab.document.text() => {
                    tab.document.record_disk_identity(identity, true);
                    tab.external_conflict = None;
                }
                Some((text, identity)) => {
                    if tab
                        .document
                        .apply_external_reload_checked(
                            result.instance,
                            result.version,
                            text,
                            identity,
                        )
                        .is_ok()
                    {
                        tab.external_conflict = None;
                        tab.undo_stack.clear();
                        tab.redo_stack.clear();
                        tab.reset_preview_list();
                    }
                }
                None => tab.external_conflict = Some(DiskState::Missing),
            }
        }
        for image in images {
            let Some(index) = self.tabs.iter().position(|tab| {
                tab.is_image() && tab.path() == Some(image.previous_path.as_path())
            }) else {
                continue;
            };
            if image.changed || image.path != image.previous_path {
                self.release_tab_image_claims(index, cx);
            }
            if image.path != image.previous_path
                && let WorkspaceTab::Image(tab) = &mut self.tabs[index]
            {
                tab.path = image.path.clone();
                tab.key = PreviewImageKey::from_local_path(&image.path);
            }
        }
        if matches!(
            &outcome,
            SyncOutcome::RemoteChecked { .. } | SyncOutcome::Synchronized { .. }
        ) {
            if let Some(identity) = exclusive.identity() {
                self.git_ui
                    .remote_checks
                    .insert(identity.worktree_root.clone(), std::time::SystemTime::now());
            }
        }
        if let Some(identity) = exclusive.identity().cloned() {
            let remotely_confirmed = matches!(
                &outcome,
                SyncOutcome::Synchronized { .. }
                    | SyncOutcome::RemoteChecked {
                        relation: markion_git_sync::HistoryRelation::Equal
                    }
            ) || (matches!(&outcome, SyncOutcome::UpToDate)
                && operation != OperationKind::CommitLocally);
            if remotely_confirmed {
                self.git_ui
                    .remote_confirmations
                    .insert(identity.worktree_root.clone(), std::time::SystemTime::now());
            }
            self.git_ui.last_outcomes.insert(identity, outcome.clone());
        }
        self.status = match outcome {
            SyncOutcome::RemoteChecked { relation } => {
                git_panel::history_label(self.language, relation).into()
            }
            SyncOutcome::Synchronized {
                pending_local_changes,
                ..
            } if pending_local_changes > 0
                || exclusive.identity().is_some_and(|identity| {
                    self.tabs.iter().any(|tab| {
                        tab.is_dirty()
                            && tab
                                .path()
                                .is_some_and(|path| path.starts_with(&identity.worktree_root))
                    })
                }) =>
            {
                self.git_label(GitMsg::NewEdits).into()
            }
            SyncOutcome::Synchronized { held_back, .. } if held_back > 0 => git_tf(
                self.language,
                GitMsg::SyncCompleteHeldBack,
                &[&held_back.to_string()],
            )
            .into(),
            SyncOutcome::Synchronized { .. } | SyncOutcome::UpToDate => {
                t(self.language, Msg::StatusGitSyncComplete).into()
            }
            SyncOutcome::AwaitingUpload { reason, .. } => {
                git_tf(self.language, GitMsg::Awaiting, &[&reason]).into()
            }
            SyncOutcome::UncertainDelivery { reason, .. } => {
                git_tf(self.language, GitMsg::Uncertain, &[&reason]).into()
            }
            SyncOutcome::NeedsAttention { .. } if !held_back_tracked.is_empty() => git_tf(
                self.language,
                GitMsg::HeldBackTrackedBlocks,
                &[&held_back_tracked
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")],
            )
            .into(),
            SyncOutcome::NeedsAttention { reason, .. } => {
                self.trf(Msg::StatusGitSyncFailed, &[&reason])
            }
            SyncOutcome::CommittedLocally { .. } => self.git_label(GitMsg::Committed).into(),
        };
        if conflict_active && let Some(identity) = exclusive.identity().cloned() {
            let operation_id = exclusive.operation_id().to_string();
            // Claim before releasing the exclusive admission so no write can
            // slip into the conflicted paths in between. A claim for the same
            // operation already held from startup stays in place.
            if let Ok(claim) =
                self.git_operations
                    .claim_conflict_paths(&identity, &operation_id, protected_paths)
                && let Some(previous) = self.git_conflict_admission.replace(claim)
                && previous.identity() != &identity
            {
                self.git_ui
                    .conflict_claims
                    .insert(previous.identity().clone(), previous);
            }
            drop(exclusive);
        } else if local_recovery && let Some(identity) = exclusive.identity().cloned() {
            let id = exclusive.operation_id().to_owned();
            if let Ok(claim) = exclusive.claim_recovery_paths(&id, protected_paths) {
                self.git_ui.recovery_guards.insert((identity, id), claim);
            }
            drop(exclusive);
        } else {
            let identity = exclusive.identity().cloned();
            drop(exclusive);
            if let Some(identity) = identity {
                self.reconcile_git_repository(identity, cx);
            }
        }
        self.refresh_file_tree(cx);
        cx.notify();
    }
}

#[allow(clippy::too_many_arguments)]
fn run_git_onboarding(
    executable: String,
    language: Language,
    mode: git_panel::GitOnboardingMode,
    workspace_root: PathBuf,
    clone_destination: PathBuf,
    remote: String,
    branch: String,
    author_name: String,
    author_email: String,
    background_fetch: bool,
    replace_remote: bool,
    cancellation: CancellationToken,
) -> Result<GitOnboardingSuccess, String> {
    let runner = GitCommandRunner::new(executable);
    let service = OnboardingService::new(runner.clone()).with_foreground_credentials();
    let author = (!author_name.is_empty()).then_some(markion_git_sync::RepositoryAuthor {
        name: author_name,
        email: author_email,
    });

    let (worktree, review, allow_empty_initial) = match mode {
        git_panel::GitOnboardingMode::CloneRepository => {
            validate_user_remote(&remote, language)?;
            let cloned = service
                .clone_repository(
                    &remote,
                    &clone_destination,
                    (!branch.is_empty()).then_some(branch.as_str()),
                    None,
                    &cancellation,
                )
                .map_err(|error| error.to_string())?;
            let review = service
                .connect_existing(&cloned.worktree)
                .map_err(|error| error.to_string())?;
            (cloned.worktree, review, cloned.empty_remote)
        }
        git_panel::GitOnboardingMode::InitializeFolder => {
            validate_user_remote(&remote, language)?;
            let branch = if branch.is_empty() { "main" } else { &branch };
            let review = service
                .initialize_notes(&workspace_root, branch, Some(&remote))
                .map_err(|error| error.to_string())?;
            (workspace_root, review, true)
        }
        git_panel::GitOnboardingMode::UseCurrentFolder => {
            let review = service
                .connect_existing(&workspace_root)
                .map_err(|error| error.to_string())?;
            (workspace_root, review, false)
        }
    };

    if !review.state.capabilities.supports_write_sync() {
        return Err(git_t(language, GitMsg::SetupReadOnly).into());
    }
    if let Some(author) = &author {
        Authentication::new(runner)
            .configure_author(&worktree, author)
            .map_err(|error| error.to_string())?;
    }

    let pending_files = review.state.worktree.changes.len();
    // A confirmed address replacement must take the attach-and-publish path
    // even when the existing origin already resolves a sync target;
    // otherwise the entered address would be silently ignored.
    let target = if !replace_remote && let Some(target) = review.target {
        target
    } else {
        let origin = service
            .origin_url(&review.repository, &cancellation)
            .map_err(|error| error.to_string())?;
        if remote.is_empty() && origin.is_none() {
            return Err(git_t(language, GitMsg::SetupRemoteHelp).into());
        }
        if mode == git_panel::GitOnboardingMode::CloneRepository
            && allow_empty_initial
            && review.state.head.is_none()
            && initial_note_paths(&review.state).is_empty()
        {
            return Ok(GitOnboardingSuccess {
                worktree,
                policy: None,
                pending_files,
            });
        }
        if !remote.is_empty() {
            service
                .attach_origin(&review.repository, &remote, replace_remote, &cancellation)
                .map_err(|error| error.to_string())?;
        }
        let publication_branch = if branch.is_empty() {
            service
                .current_branch_name(&review.repository, &cancellation)
                .map_err(|error| error.to_string())?
        } else {
            branch.clone()
        };
        let current = review
            .repository
            .status()
            .map_err(|error| error.to_string())?;
        if current.head.is_none() {
            let paths = initial_note_paths(&current);
            if paths.is_empty() {
                return Ok(GitOnboardingSuccess {
                    worktree,
                    policy: None,
                    pending_files,
                });
            }
            service
                .create_initial_commit(&review.repository, &paths, "Start notes", &cancellation)
                .map_err(|error| error.to_string())?;
        }
        service
            .publish_first_branch(
                &review.repository,
                "origin",
                &publication_branch,
                None,
                &cancellation,
            )
            .map_err(|error| match error {
                markion_git_sync::OnboardingError::UnrelatedRemoteHistory { .. } => {
                    git_t(language, GitMsg::SetupUnrelatedRemote).into()
                }
                error => format!("{error}. {}", git_t(language, GitMsg::PublicationRetryHint)),
            })?
            .target
    };
    let policy = default_notes_policy(
        review.repository.identity().clone(),
        target,
        background_fetch,
    );
    PolicyStore::new(default_git_sync_policy_path())
        .update(|policies| policies.upsert(policy.clone()))
        .map_err(|error| error.to_string())?;
    Ok(GitOnboardingSuccess {
        worktree,
        policy: Some(policy),
        pending_files,
    })
}

fn default_notes_policy(
    identity: markion_git_sync::RepositoryIdentity,
    target: SyncTarget,
    background_fetch: bool,
) -> RepositoryPolicy {
    RepositoryPolicy {
        identity,
        target,
        tracked_roots: vec![PathBuf::new()],
        new_file_rules: vec![NewFileRule {
            root: PathBuf::new(),
            classes: BTreeSet::from([
                NewFileClass::Markdown,
                NewFileClass::Text,
                NewFileClass::Image,
            ]),
        }],
        message_template: String::new(),
        include_device_name: false,
        background_fetch,
        last_confirmed_remote: None,
        acknowledged_resource_omissions: Vec::new(),
        allowed_extensions: Default::default(),
        included_once: Vec::new(),
    }
}

fn initial_note_paths(state: &RepositoryState) -> Vec<PathBuf> {
    let mut paths = state
        .worktree
        .changes
        .iter()
        .filter(|change| {
            !change.path.components().any(|component| {
                matches!(component, std::path::Component::Normal(name) if name.to_string_lossy().starts_with('.'))
            }) && matches!(
                NewFileClass::classify(&change.path),
                Some(NewFileClass::Markdown | NewFileClass::Text | NewFileClass::Image)
            )
        })
        .map(|change| change.path.clone())
        .collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    paths
}

fn validate_user_remote(remote: &str, language: Language) -> Result<RemoteUrl, String> {
    let remote = RemoteUrl::parse(remote).map_err(|error| error.to_string())?;
    if matches!(
        remote.transport,
        RemoteTransport::Https | RemoteTransport::Ssh
    ) {
        Ok(remote)
    } else {
        Err(git_t(language, GitMsg::SetupRemoteHelp).into())
    }
}

fn suggested_clone_destination(workspace_root: &Path, remote: &str) -> Option<PathBuf> {
    let without_query = remote.split(['?', '#']).next().unwrap_or(remote);
    let name = without_query
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', ':', '\\'])
        .next()?
        .strip_suffix(".git")
        .unwrap_or_else(|| {
            without_query
                .trim_end_matches(['/', '\\'])
                .rsplit(['/', ':', '\\'])
                .next()
                .unwrap_or("")
        })
        .trim();
    if name.is_empty()
        || matches!(name, "." | "..")
        || name.chars().any(|character| {
            character.is_control() || matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*')
        })
    {
        return None;
    }
    Some(workspace_root.parent().unwrap_or(workspace_root).join(name))
}

fn resolve_clone_destination(
    workspace_root: &Path,
    remote: &str,
    entered: &str,
    language: Language,
) -> Result<PathBuf, String> {
    let path = if entered.is_empty() {
        suggested_clone_destination(workspace_root, remote)
            .ok_or_else(|| git_t(language, GitMsg::CloneDestinationRequired).to_string())?
    } else {
        let entered = PathBuf::from(entered);
        if entered.is_absolute() {
            entered
        } else {
            workspace_root
                .parent()
                .unwrap_or(workspace_root)
                .join(entered)
        }
    };
    let path = std::path::absolute(path).map_err(|error| error.to_string())?;
    let current = std::path::absolute(workspace_root).map_err(|error| error.to_string())?;
    if path.starts_with(&current) {
        return Err(git_t(language, GitMsg::CloneDestinationOutside).into());
    }
    if path.exists() {
        return Err(git_t(language, GitMsg::CloneDestinationExists).into());
    }
    Ok(path)
}

fn sync_outcome_needs_authentication(outcome: &SyncOutcome) -> bool {
    match outcome {
        SyncOutcome::AwaitingUpload { reason, .. }
        | SyncOutcome::NeedsAttention { reason, .. }
        | SyncOutcome::UncertainDelivery { reason, .. } => authentication_message(reason),
        _ => false,
    }
}

fn authentication_message(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    [
        "authentication",
        "credential",
        "could not read username",
        "could not read password",
        "permission denied",
        "enter passphrase for key",
        "authenticity of host",
        "host key is not cached",
        "host key verification failed",
        "remote host identification has changed",
    ]
    .iter()
    .any(|needle| message.contains(needle))
}

fn run_git_operation(
    registry: GitOperationRegistry,
    store: PolicyStore,
    executable: String,
    mut policy: RepositoryPolicy,
    buffers: Vec<GitBufferSnapshot>,
    images: Vec<GitImageSnapshot>,
    operation: markion_git_sync::OperationKind,
    cancellation: CancellationToken,
    generation: u64,
    phase: Arc<std::sync::Mutex<Option<markion_git_sync::OperationPhase>>>,
    version_request: Option<GitVersionCommitRequest>,
) -> Result<GitSyncCompletion, String> {
    let operation_id = format!(
        "sync-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let exclusive = registry
        .begin_exclusive(&policy.identity, &operation_id)
        .map_err(|error| error.to_string())?;
    if exclusive.coalesced() {
        return Err("this synchronization request is already running".to_string());
    }
    let captures_content = matches!(
        operation,
        markion_git_sync::OperationKind::SyncNow | markion_git_sync::OperationKind::CommitLocally
    );
    let repository = GitRepository::discover(
        GitCommandRunner::new(executable),
        &policy.identity.worktree_root,
    )
    .map_err(|error| error.to_string())?;
    if repository.identity() != &policy.identity {
        return Err("repository identity changed".to_string());
    }
    if registry.content_generation(&policy.identity) != generation {
        return Err("documents changed while preparing the snapshot; retry synchronization".into());
    }
    let before = repository.status().map_err(|error| error.to_string())?;
    // Buffers and changes held back from the automatic commit; they are
    // neither saved, inspected, nor committed by this operation.
    let mut held_back_buffers = HashSet::new();
    let mut held_back_changes = HashSet::new();
    if captures_content {
        if let Some(request) = &version_request {
            if request.message.trim().is_empty()
                || request.selected.is_empty()
                || request.expected_head != before.head
                || request.selected.iter().any(|path| {
                    let current = buffers
                        .iter()
                        .find(|buffer| {
                            buffer.dirty
                                && buffer
                                    .path
                                    .strip_prefix(&policy.identity.worktree_root)
                                    .is_ok_and(|relative| relative == path)
                        })
                        .map(|buffer| {
                            markion_git_sync::content_fingerprint_bytes(buffer.text.as_bytes())
                        })
                        .unwrap_or_else(|| {
                            repository
                                .content_fingerprint(path)
                                .unwrap_or_else(|_| "unavailable".into())
                        });
                    request.reviewed_fingerprints.get(path) != Some(&current)
                })
                || request.selected.iter().any(|path| {
                    !before
                        .worktree
                        .changes
                        .iter()
                        .any(|change| change.path == *path)
                        && !buffers.iter().any(|buffer| {
                            buffer.dirty
                                && buffer
                                    .path
                                    .strip_prefix(&policy.identity.worktree_root)
                                    .is_ok_and(|relative| relative == path)
                        })
                })
            {
                return Err("the local-version draft changed; refresh and review it again".into());
            }
        }
        if before.worktree.has_external_staging
            || before.worktree.has_conflicts
            || before.worktree.operation_in_progress.is_some()
            || !before.capabilities.supports_write_sync()
            || repository
                .resolve_sync_target()
                .map_err(|e| e.to_string())?
                != policy.target
        {
            return Err(
                "resolve repository staging or active operations before saving a sync snapshot"
                    .into(),
            );
        }
        // Check the entire inventory before saving any buffer. Held-back
        // exceptions stay visible and uncommitted but never block the rest;
        // an explicitly selected local version must still be fully approved.
        let partition = policy.partition(&before.worktree.changes, &repository);
        for change in before.worktree.changes.iter().filter(|change| {
            version_request
                .as_ref()
                .is_none_or(|request| request.selected.contains(&change.path))
        }) {
            let automatic = partition.automatic.contains(&change.path);
            if version_request.is_some() && !automatic {
                return Err(format!(
                    "{} is outside the approved synchronization scope",
                    change.path.display()
                ));
            }
            if automatic {
                repository
                    .validate_write_path(&change.path)
                    .map_err(|e| e.to_string())?;
            }
        }
        let mut dirty_relatives = Vec::new();
        for buffer in buffers.iter().filter(|buffer| {
            buffer.dirty
                && version_request.as_ref().is_none_or(|request| {
                    buffer
                        .path
                        .strip_prefix(&policy.identity.worktree_root)
                        .is_ok_and(|relative| request.selected.contains(relative))
                })
        }) {
            let relative = buffer
                .path
                .strip_prefix(&policy.identity.worktree_root)
                .map_err(|e| e.to_string())?;
            repository
                .validate_write_path(relative)
                .map_err(|e| e.to_string())?;
            dirty_relatives.push(relative.to_path_buf());
        }
        // One batched tracked query and one batched ignore query, however
        // many buffers are dirty.
        let tracked = repository
            .tracked_among(&dirty_relatives)
            .map_err(|e| e.to_string())?;
        let untracked = dirty_relatives
            .iter()
            .filter(|relative| !tracked.contains(*relative))
            .cloned()
            .collect::<Vec<_>>();
        let ignored = repository
            .ignored_among(&untracked)
            .map_err(|e| e.to_string())?;
        for relative in &dirty_relatives {
            let allowed = if tracked.contains(relative) {
                policy.tracked_path_allowed(relative)
            } else {
                policy.new_path_allowed(relative, ignored.contains(relative), false)
                    || policy
                        .included_once
                        .iter()
                        .any(|record| record.path == *relative)
            };
            if allowed {
                continue;
            }
            if version_request.is_some() {
                return Err(format!(
                    "{} is outside the approved synchronization scope",
                    relative.display()
                ));
            }
            // Excluded buffers remain untouched (unsaved) and visibly excluded.
            held_back_buffers.insert(policy.identity.worktree_root.join(relative));
        }
        held_back_changes.extend(
            partition
                .held_back
                .iter()
                .map(|held| held.path.clone())
                .chain(partition.ignored.iter().cloned()),
        );
    }
    if captures_content {
        let mut notes = std::collections::BTreeMap::new();
        for change in before.worktree.changes.iter().filter(|change| {
            !held_back_changes.contains(&change.path)
                && version_request
                    .as_ref()
                    .is_none_or(|request| request.selected.contains(&change.path))
        }) {
            if matches!(
                markion_git_sync::NewFileClass::classify(&change.path),
                Some(markion_git_sync::NewFileClass::Markdown)
            ) {
                let absolute = policy.identity.worktree_root.join(&change.path);
                if let Ok(text) = fs::read_to_string(&absolute) {
                    notes.insert(absolute, text);
                }
            }
        }
        for buffer in buffers.iter().filter(|buffer| {
            !held_back_buffers.contains(&buffer.path)
                && version_request.as_ref().is_none_or(|request| {
                    buffer
                        .path
                        .strip_prefix(&policy.identity.worktree_root)
                        .is_ok_and(|relative| request.selected.contains(relative))
                })
        }) {
            let held_back = buffer
                .path
                .strip_prefix(&policy.identity.worktree_root)
                .is_ok_and(|relative| held_back_changes.contains(relative));
            if held_back {
                continue;
            }
            if buffer.dirty || notes.contains_key(&buffer.path) {
                notes.insert(buffer.path.clone(), buffer.text.clone());
            }
        }
        let inputs = notes
            .iter()
            .map(|(path, text)| (path.as_path(), text.as_str()))
            .collect::<Vec<_>>();
        let reports = inspect_notes_attachments(&repository, &policy, &inputs)
            .map_err(|error| error.to_string())?;
        for ((path, _), report) in notes.iter().zip(reports) {
            if let Some(issue) = report
                .issues
                .iter()
                .find(|issue| !issue.previously_acknowledged)
            {
                return Err(format!(
                    "{}: attachment '{}' requires attention ({:?})",
                    path.display(),
                    issue.authored_url,
                    issue.kind
                ));
            }
        }
    }
    for buffer in buffers.iter().filter(|buffer| {
        captures_content
            && buffer.dirty
            && !held_back_buffers.contains(&buffer.path)
            && version_request.as_ref().is_none_or(|request| {
                buffer
                    .path
                    .strip_prefix(&policy.identity.worktree_root)
                    .is_ok_and(|relative| request.selected.contains(relative))
            })
    }) {
        if !read_document_source(&buffer.path).is_ok_and(|(disk, _)| disk == buffer.text) {
            save_text_snapshot(&buffer.path, buffer.known.as_ref(), &buffer.text)
                .map_err(|error| error.to_string())?;
        }
    }
    let state = repository.status().map_err(|error| error.to_string())?;
    let paths = if let Some(request) = &version_request {
        if request.expected_head != state.head
            || request.selected.iter().any(|path| {
                !state
                    .worktree
                    .changes
                    .iter()
                    .any(|change| change.path == *path)
            })
        {
            return Err("the local-version draft changed; refresh and review it again".into());
        }
        let mut paths = request.selected.iter().cloned().collect::<Vec<_>>();
        paths.sort();
        paths
    } else if captures_content {
        // Exactly what the engine's preflight approves; held-back changes
        // stay in the worktree.
        policy
            .partition(&state.worktree.changes, &repository)
            .automatic
    } else {
        Vec::new()
    };
    let before_head = state.head.clone();
    let worktree_root = policy.identity.worktree_root.clone();
    let plan = SyncPlan {
        operation_id: operation_id.clone(),
        identity: policy.identity.clone(),
        target: policy.target.clone(),
        expected_head: state.head,
        content_fingerprints: paths
            .iter()
            .map(|path| {
                repository
                    .content_fingerprint(path)
                    .map(|fingerprint| (path.clone(), fingerprint))
                    .map_err(|error| error.to_string())
            })
            .collect::<Result<Vec<_>, _>>()?,
        message: version_request
            .as_ref()
            .map(|request| request.message.clone())
            .unwrap_or_else(|| policy.render_message(&paths, None, std::time::SystemTime::now())),
        paths,
    };
    let data = markion::default_git_sync_data_dir();
    let journal = JournalStore::new(data.join("journal.toml"), data.join("recovery"));
    let gate = Arc::new(std::sync::Mutex::new(Some(exclusive)));
    let observer_gate = gate.clone();
    let observer_registry = registry.clone();
    let observer_identity = policy.identity.clone();
    let observer_id = operation_id.clone();
    let engine = GitSyncEngine::new(repository, journal.clone(), SyncOptions::default())
        .with_foreground_credentials()
        .with_observer(move |current| {
            use markion_git_sync::{OperationPhase, SyncEngineError};
            *phase.lock().unwrap_or_else(|e| e.into_inner()) = Some(current);
            let mut gate = observer_gate.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(
                current,
                OperationPhase::Fetching | OperationPhase::Pushing | OperationPhase::Verifying
            ) {
                gate.take();
            } else if matches!(
                current,
                OperationPhase::Staging
                    | OperationPhase::Committing
                    | OperationPhase::Integrating
                    | OperationPhase::Resolving
            ) && gate.is_none()
            {
                *gate = Some(
                    observer_registry
                        .begin_exclusive(&observer_identity, &observer_id)
                        .map_err(|_| SyncEngineError::UnsafeRepositoryState)?,
                );
                if current == OperationPhase::Integrating
                    && observer_registry.content_generation(&observer_identity) != generation
                {
                    return Err(SyncEngineError::StalePlan);
                }
            }
            Ok(())
        });
    if operation == markion_git_sync::OperationKind::CheckRemote {
        gate.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
    let mut held_back_tracked = Vec::new();
    let outcome = match operation {
        markion_git_sync::OperationKind::CommitLocally if version_request.is_some() => {
            engine.commit_selected(&plan, &policy, &cancellation)
        }
        markion_git_sync::OperationKind::CommitLocally => {
            engine.commit_locally(&plan, &policy, None, &cancellation)
        }
        markion_git_sync::OperationKind::CheckRemote => {
            engine.check_remote(&plan, &policy, None, &cancellation)
        }
        markion_git_sync::OperationKind::PullUpdates => {
            engine.pull_updates(&plan, &mut policy, None, &cancellation)
        }
        markion_git_sync::OperationKind::PushCommits => {
            engine.push_commits(&plan, &mut policy, None, &cancellation)
        }
        _ => engine.sync_now(&plan, &mut policy, None, None, &cancellation),
    }
    .unwrap_or_else(|error| {
        if let markion_git_sync::SyncEngineError::HeldBackTrackedChanges { paths } = &error {
            held_back_tracked = paths.clone();
        }
        SyncOutcome::NeedsAttention {
            phase: journal
                .load()
                .ok()
                .and_then(|entries| {
                    entries
                        .active
                        .into_iter()
                        .find(|entry| entry.operation_id == operation_id)
                })
                .map(|entry| entry.phase)
                .unwrap_or(markion_git_sync::OperationPhase::Preparing),
            reason: error.to_string(),
        }
    });
    let exclusive = gate
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .map(Ok)
        .unwrap_or_else(|| registry.begin_exclusive(&policy.identity, &operation_id))
        .map_err(|e| e.to_string())?;
    // Include-once approvals end once the file is committed or gone.
    if !policy.included_once.is_empty() {
        let approved = policy
            .included_once
            .iter()
            .map(|record| record.path.clone())
            .collect::<Vec<_>>();
        if let Ok(tracked) = engine.repository().tracked_among(&approved) {
            let root = policy.identity.worktree_root.clone();
            policy.prune_included_once(|path| !tracked.contains(path) && root.join(path).exists());
        }
    }
    let _ = store.update(|policies| {
        // Disconnect while a network request is running must not reconnect the policy.
        if policies
            .repositories
            .iter()
            .any(|saved| saved.identity == policy.identity)
        {
            policies.upsert(policy);
        }
    });
    let cancellation = CancellationToken::new();
    let resolving = matches!(
        outcome,
        SyncOutcome::NeedsAttention { phase, .. }
            if phase == OperationPhase::Resolving || local_recovery_phase(phase)
    );
    let after = engine
        .repository()
        .status()
        .map_err(|error| error.to_string())?;
    let after_head = after.head;
    let renames = match (before_head.as_ref(), after_head.as_ref()) {
        (Some(before), Some(after)) if before != after && !resolving => engine
            .repository()
            .renames_between(before, after, &cancellation)
            .map_err(|error| error.to_string())?,
        _ => Vec::new(),
    };
    let mapped_path = |path: &Path| {
        let relative = path.strip_prefix(&worktree_root).ok();
        relative
            .and_then(|relative| {
                renames
                    .iter()
                    .find_map(|(from, to)| (from == relative).then_some(to))
            })
            .map(|relative| worktree_root.join(relative))
            .unwrap_or_else(|| path.to_path_buf())
    };
    let buffers = if resolving
        || matches!(
            operation,
            markion_git_sync::OperationKind::CheckRemote
                | markion_git_sync::OperationKind::PushCommits
        ) {
        Vec::new()
    } else {
        buffers
            .into_iter()
            .map(|buffer| {
                let path = mapped_path(&buffer.path);
                GitBufferResult {
                    instance: buffer.instance,
                    version: buffer.version,
                    source: read_document_source(&path).ok(),
                    previous_path: buffer.path,
                    path,
                }
            })
            .collect()
    };
    let images = images
        .into_iter()
        .map(|image| {
            let path = mapped_path(&image.path);
            GitImageResult {
                changed: file_fingerprint(&path) != image.fingerprint,
                previous_path: image.path,
                path,
            }
        })
        .collect();
    let protected_paths = if matches!(
        outcome,
        SyncOutcome::NeedsAttention {
            phase: markion_git_sync::OperationPhase::Resolving,
            ..
        }
    ) {
        git_conflicts::conflict_claim_paths(engine.repository(), &journal, &operation_id)
    } else if resolving {
        // A recovery record can outlive the Git process indefinitely. Only
        // protect the entire root when we cannot identify its affected files.
        journal
            .load()
            .ok()
            .and_then(|entries| {
                entries.active.into_iter().find(|record| {
                    &record.identity == engine.repository().identity()
                        && record.operation_id == operation_id
                })
            })
            .and_then(|record| engine.recovery_paths(&record, &after.worktree).ok())
            .unwrap_or_else(|| vec![worktree_root.clone()])
    } else {
        Vec::new()
    };
    Ok(GitSyncCompletion {
        _exclusive: exclusive,
        operation,
        outcome,
        buffers,
        images,
        protected_paths,
        held_back_tracked,
    })
}

fn file_fingerprint(path: &Path) -> Option<(u64, u128)> {
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((metadata.len(), modified))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_now_without_markion_policy_starts_existing_repository_setup() {
        assert_eq!(
            sync_now_route(SyncPolicies::empty(), Path::new("notes"), None),
            SyncNowRoute::SetupExistingRepository
        );
    }

    #[test]
    fn adoption_decision_adopts_an_eligible_workspace_repository() {
        let workspace = Path::new("notes");
        let identity = markion_git_sync::RepositoryIdentity::new(
            workspace.to_path_buf(),
            workspace.join(".git"),
            workspace.join(".git"),
        );
        let target = adoptable_sync_target();
        assert_eq!(
            adoption_decision(
                workspace,
                &identity,
                &adoptable_repository_state(),
                &[PathBuf::from("a.md"), PathBuf::from("img/pic.png")],
                Some(&target),
            ),
            RepositoryAdoption::Adopted { identity, target }
        );
    }

    #[test]
    fn adoption_decision_falls_back_to_setup_for_ineligible_repositories() {
        let workspace = Path::new("notes");
        let identity = markion_git_sync::RepositoryIdentity::new(
            workspace.to_path_buf(),
            workspace.join(".git"),
            workspace.join(".git"),
        );
        let state = adoptable_repository_state();
        let target = adoptable_sync_target();
        let tracked = [PathBuf::from("a.md")];

        // Workspace is a subdirectory of the discovered worktree.
        let parent = Path::new(".");
        let parent_identity = markion_git_sync::RepositoryIdentity::new(
            parent.to_path_buf(),
            parent.join(".git"),
            parent.join(".git"),
        );
        assert_eq!(
            adoption_decision(workspace, &parent_identity, &state, &tracked, Some(&target)),
            RepositoryAdoption::NeedsSetup
        );
        // Repository has no commit yet.
        assert_eq!(
            adoption_decision(
                workspace,
                &identity,
                &markion_git_sync::RepositoryState {
                    head: None,
                    ..state.clone()
                },
                &tracked,
                Some(&target),
            ),
            RepositoryAdoption::NeedsSetup
        );
        // Origin does not resolve to one fetch/push destination.
        assert_eq!(
            adoption_decision(workspace, &identity, &state, &tracked, None),
            RepositoryAdoption::NeedsSetup
        );
        // Tracked content includes files outside the notes-like classes.
        assert_eq!(
            adoption_decision(
                workspace,
                &identity,
                &state,
                &[PathBuf::from("a.md"), PathBuf::from("src/main.rs")],
                Some(&target),
            ),
            RepositoryAdoption::NeedsSetup
        );
    }

    #[test]
    fn remote_submission_rejects_invalid_and_required_empty_addresses() {
        use RemoteSubmissionAction::RejectSyntax;
        // Clone/initialize routes require an address; connecting the current
        // folder may leave it empty to keep the existing binding.
        assert_eq!(
            remote_submission_decision(true, None, "", None, false, false),
            RejectSyntax
        );
        assert_eq!(
            remote_submission_decision(false, None, "", None, false, false),
            RemoteSubmissionAction::Proceed {
                replace_remote: false
            }
        );
        assert_eq!(
            remote_submission_decision(false, None, "../remote.git", None, false, false),
            RejectSyntax
        );
    }

    #[test]
    fn remote_submission_probes_new_addresses_and_confirms_unreachable() {
        let address = "https://example.invalid/notes.git";
        // A new address starts with a probe; the identical existing origin
        // skips it entirely.
        assert_eq!(
            remote_submission_decision(false, None, address, None, false, false),
            RemoteSubmissionAction::NeedsProbe
        );
        assert_eq!(
            remote_submission_decision(false, Some(address), address, None, false, false),
            RemoteSubmissionAction::Proceed {
                replace_remote: false
            }
        );
        // Reachable: proceed without attaching to any existing origin.
        assert_eq!(
            remote_submission_decision(false, None, address, Some(false), false, false),
            RemoteSubmissionAction::Proceed {
                replace_remote: false
            }
        );
        // Unreachable: warn first, proceed only after explicit confirmation.
        assert_eq!(
            remote_submission_decision(false, None, address, Some(true), false, false),
            RemoteSubmissionAction::NeedsUnreachableConfirm
        );
        assert_eq!(
            remote_submission_decision(false, None, address, Some(true), true, false),
            RemoteSubmissionAction::Proceed {
                replace_remote: false
            }
        );
    }

    #[test]
    fn remote_submission_requires_explicit_reset_for_differing_origin() {
        let address = "https://example.invalid/notes.git";
        let existing = "https://old.example/notes.git";
        assert_eq!(
            remote_submission_decision(false, Some(existing), address, Some(false), false, false),
            RemoteSubmissionAction::NeedsResetConfirm
        );
        assert_eq!(
            remote_submission_decision(false, Some(existing), address, Some(true), true, false),
            RemoteSubmissionAction::NeedsResetConfirm
        );
        assert_eq!(
            remote_submission_decision(false, Some(existing), address, Some(true), true, true),
            RemoteSubmissionAction::Proceed {
                replace_remote: true
            }
        );
    }

    fn adoptable_repository_state() -> RepositoryState {
        RepositoryState {
            head: Some(
                markion_git_sync::GitObjectId::parse("0123456789abcdef0123456789abcdef01234567")
                    .unwrap(),
            ),
            branch: Some("main".into()),
            upstream: Some("origin/main".into()),
            worktree: Default::default(),
            capabilities: RepositoryCapabilities {
                ordinary_worktree: true,
                ..RepositoryCapabilities::default()
            },
            history: Default::default(),
            checked_at: std::time::SystemTime::UNIX_EPOCH,
        }
    }

    fn adoptable_sync_target() -> SyncTarget {
        SyncTarget {
            local_branch: "main".into(),
            remote: "origin".into(),
            remote_branch: "main".into(),
            destination_ref: "refs/heads/main".into(),
            fetch_url: "https://example.invalid/notes.git".into(),
            push_url: "https://example.invalid/notes.git".into(),
        }
    }

    #[test]
    fn sync_now_uses_workspace_policy_when_active_tab_is_foreign() {
        let repository_root = PathBuf::from("repository");
        let policy = RepositoryPolicy {
            identity: markion_git_sync::RepositoryIdentity::new(
                repository_root.clone(),
                repository_root.join(".git"),
                repository_root.join(".git"),
            ),
            target: markion_git_sync::SyncTarget {
                local_branch: "main".into(),
                remote: "origin".into(),
                remote_branch: "main".into(),
                destination_ref: "refs/heads/main".into(),
                fetch_url: "https://example.invalid/notes.git".into(),
                push_url: "https://example.invalid/notes.git".into(),
            },
            tracked_roots: vec![PathBuf::new()],
            new_file_rules: Vec::new(),
            message_template: String::new(),
            include_device_name: false,
            background_fetch: false,
            last_confirmed_remote: None,
            acknowledged_resource_omissions: Vec::new(),
            allowed_extensions: Default::default(),
            included_once: Vec::new(),
        };
        let mut policies = SyncPolicies::empty();
        policies.upsert(policy.clone());

        assert_eq!(
            sync_now_route(
                policies,
                &repository_root.join("notes"),
                Some(Path::new("another-repository/foreign.md")),
            ),
            SyncNowRoute::Configured(policy)
        );
    }

    #[test]
    fn onboarding_selects_one_contextual_route_and_escalates_mixed_repositories() {
        let workspace = Path::new("notes");
        let ordinary = RepositoryCapabilities {
            ordinary_worktree: true,
            ..RepositoryCapabilities::default()
        };
        assert_eq!(
            onboarding_route(workspace, None, false, false),
            (git_panel::GitOnboardingMode::CloneRepository, false)
        );
        assert_eq!(
            onboarding_route(workspace, None, true, false),
            (git_panel::GitOnboardingMode::InitializeFolder, false)
        );
        assert_eq!(
            onboarding_route(workspace, Some(workspace), true, false),
            (git_panel::GitOnboardingMode::UseCurrentFolder, false)
        );
        assert_eq!(
            onboarding_route(workspace, Some(workspace), true, true),
            (git_panel::GitOnboardingMode::UseCurrentFolder, true)
        );
        assert_eq!(
            onboarding_route(workspace, Some(Path::new(".")), true, false),
            (git_panel::GitOnboardingMode::UseCurrentFolder, true)
        );
        assert!(!has_unrelated_tracked_content(&[
            PathBuf::from("notes.md"),
            PathBuf::from("draft.txt"),
            PathBuf::from("images/diagram.png"),
        ]));
        assert!(!has_unrelated_tracked_content(&[
            PathBuf::from("notes.md"),
            PathBuf::from(".gitignore"),
            PathBuf::from(".obsidian/app.json"),
            PathBuf::from("LICENSE"),
        ]));
        assert!(has_unrelated_tracked_content(&[
            PathBuf::from("notes.md"),
            PathBuf::from("Cargo.toml"),
        ]));
        assert!(!repository_onboarding_requires_advanced(
            workspace,
            workspace,
            ordinary,
            &[PathBuf::from("notes.md"), PathBuf::from("diagram.png")],
        ));
        assert!(repository_onboarding_requires_advanced(
            workspace,
            workspace,
            ordinary,
            &[PathBuf::from("notes.md"), PathBuf::from("Cargo.toml")],
        ));
        assert!(repository_onboarding_requires_advanced(
            workspace,
            Path::new("."),
            ordinary,
            &[PathBuf::from("notes.md")],
        ));
        assert!(repository_onboarding_requires_advanced(
            workspace,
            workspace,
            RepositoryCapabilities::default(),
            &[PathBuf::from("notes.md")],
        ));
    }

    #[test]
    fn clone_destination_is_derived_from_https_and_ssh_repository_names() {
        let workspace = PathBuf::from("C:/notes/current");
        assert_eq!(
            suggested_clone_destination(&workspace, "https://example.invalid/user/My Notes.git"),
            Some(PathBuf::from("C:/notes/My Notes"))
        );
        assert_eq!(
            suggested_clone_destination(&workspace, "git@example.invalid:user/wiki.git"),
            Some(PathBuf::from("C:/notes/wiki"))
        );
    }

    #[test]
    fn user_onboarding_rejects_local_transport_and_nested_clone_destination() {
        assert!(validate_user_remote("", Language::En).is_err());
        assert!(validate_user_remote("../remote.git", Language::En).is_err());
        assert!(
            validate_user_remote("https://example.invalid/user/notes.git", Language::En).is_ok()
        );
        let workspace = tempfile::tempdir().unwrap();
        let nested = workspace.path().join("child").display().to_string();
        assert!(
            resolve_clone_destination(
                workspace.path(),
                "https://example.invalid/notes.git",
                &nested,
                Language::En
            )
            .is_err()
        );
    }

    #[test]
    fn initial_notes_filter_excludes_hidden_and_arbitrary_files() {
        let change = |path: &str| markion_git_sync::FileChange {
            path: PathBuf::from(path),
            original_path: None,
            kind: markion_git_sync::ChangeKind::Untracked,
            index_status: '?',
            worktree_status: '?',
            conflict: None,
        };
        let state = RepositoryState {
            head: None,
            branch: Some("main".into()),
            upstream: None,
            worktree: markion_git_sync::WorktreeState {
                changes: vec![
                    change("note.md"),
                    change("images/photo.png"),
                    change(".env"),
                    change("private.key"),
                    change(".hidden/note.md"),
                ],
                ..Default::default()
            },
            capabilities: markion_git_sync::RepositoryCapabilities {
                ordinary_worktree: true,
                ..Default::default()
            },
            history: markion_git_sync::HistoryRelation::Unknown,
            checked_at: std::time::SystemTime::now(),
        };
        assert_eq!(
            initial_note_paths(&state),
            vec![PathBuf::from("images/photo.png"), PathBuf::from("note.md")]
        );
    }

    #[test]
    fn authentication_failures_offer_an_explicit_retry_only_for_auth_messages() {
        assert!(authentication_message(
            "fatal: Authentication failed for 'https://example.invalid/notes.git'"
        ));
        assert!(authentication_message("Permission denied (publickey)."));
        assert!(authentication_message(
            "The authenticity of host cannot be established"
        ));
        assert!(!authentication_message("non-fast-forward update rejected"));
    }
}
