//! Shared issue operations and result types (`ADR-CLI-AND-MCP`).
//! Both adapters pass raw values to the core for consistent validation
//! and error codes (`REQ-SURFACE-PARITY`).

use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::Serialize;

use crate::check::Finding;
use crate::error::{Error, ErrorCode, Result};
use crate::guide::Surface;
use crate::handoff::{self, Handoff};
use crate::id::{Id, Prefix};
use crate::issue::{
    Issue, IssueType, Priority, ProblemCode, Severity, Status, check_tag, check_title,
};
use crate::lifecycle::{self, Checklist};
use crate::markdown::{joined, stored};
use crate::relations::{ChildCounts, Entry, Graph, IssueRef, NotReady};
use crate::store::{IssueFile, Project};
use crate::timestamp::Timestamp;

/// The result of `init`.
// @mara implements REQ-JSON-OUTPUT
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Initialized {
    /// The absolute path of the created `.zban/` directory.
    pub path: String,
    pub prefix: String,
    /// The absolute path of the `.zban/` directory of the project that
    /// encloses the new one, if any (`REQ-ONE-FILE`).
    pub enclosing: Option<String>,
}

/// An issue as `list` returns it and as mutations return it.
// @mara implements REQ-JSON-OUTPUT
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IssueView {
    pub id: Id,
    pub title: String,
    pub status: Status,
    #[serde(rename = "type")]
    pub issue_type: IssueType,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub parent: Option<Id>,
    pub blocked_by: Vec<Id>,
    pub related: Vec<Id>,
    pub discovered_from: Option<Id>,
    pub created_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    /// The absolute path of the issue file.
    pub path: String,
    pub checklist: Checklist,
    /// Direct children only, as `list --all --parent` selects them, apart
    /// from the issue itself (`REQ-JSON-OUTPUT`).
    pub child_counts: ChildCounts,
    pub ready: bool,
    /// Every reason from `REQ-READY`; empty exactly when `ready`.
    pub not_ready: Vec<NotReady>,
}

/// An [`IssueView`] with the handoff time (`REQ-HANDOFF`) and any body match.
// @mara implements REQ-JSON-OUTPUT
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListedIssue {
    #[serde(flatten)]
    pub issue: IssueView,
    /// `None` without a note or for a note whose heading has no time.
    pub handoff_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<MatchExcerpt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchExcerpt {
    pub field: MatchField,
    /// One-based line number in the issue body.
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchField {
    Body,
}

/// An issue as `show` returns it: an [`IssueView`] with the body, the
/// handoff note and the reverse relations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IssueDetail {
    #[serde(flatten)]
    pub issue: IssueView,
    pub body: String,
    pub handoff: Option<Handoff>,
    pub children: Vec<Id>,
    pub blocks: Vec<Id>,
    pub related_from: Vec<Id>,
    pub discovered: Vec<Id>,
}

/// The result of `list` and `show`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issues<T> {
    pub issues: Vec<T>,
    pub warnings: Vec<Warning>,
}

/// A file that `list` or `show` skipped, with a code from `REQ-CHECK`.
// @mara implements REQ-DAMAGED-DATA
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Warning {
    pub code: ProblemCode,
    /// The absolute path of the skipped file.
    pub path: String,
    pub message: String,
}

/// The result of `check`: every finding, ordered by path, then code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checked {
    pub findings: Vec<Finding>,
}

impl Checked {
    /// Whether any finding is an error, which makes the check fail.
    pub fn has_errors(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.severity == Severity::Error)
    }
}

/// The result of `guide`: the agent guide, or `None` outside a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Guide {
    pub guide: Option<String>,
}

/// A `create` request.
#[derive(Debug, Clone, Default)]
pub struct CreateRequest {
    pub title: String,
    pub issue_type: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub tags: Vec<String>,
    pub parent: Option<String>,
    pub blocked_by: Vec<String>,
    pub related: Vec<String>,
    pub discovered_from: Option<String>,
    pub body: Option<String>,
}

/// A `list` request. Repeated values of one filter match any of them, and
/// every given filter must match (`REQ-LIST-FILTERS`).
#[derive(Debug, Clone, Default)]
pub struct ListRequest {
    pub statuses: Vec<String>,
    pub types: Vec<String>,
    pub priorities: Vec<String>,
    pub tags: Vec<String>,
    /// Excludes every issue that carries any of these tags, even one that
    /// `tags` selects.
    // @mara implements REQ-LIST-FILTERS
    pub not_tags: Vec<String>,
    /// Matches direct children of this issue only.
    pub parent: Option<String>,
    pub ready: bool,
    /// Matched case-insensitively against the title and the body.
    pub search: Option<String>,
    /// Includes closed issues.
    pub all: bool,
}

/// An `update` request. A `no_<key>` flag removes the value and excludes
/// `<key>`.
#[derive(Debug, Clone, Default)]
pub struct UpdateRequest {
    pub id: String,
    pub title: Option<String>,
    pub status: Option<String>,
    pub issue_type: Option<String>,
    pub priority: Option<String>,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub parent: Option<String>,
    pub no_parent: bool,
    pub add_blocked_by: Vec<String>,
    pub remove_blocked_by: Vec<String>,
    pub add_related: Vec<String>,
    pub remove_related: Vec<String>,
    pub discovered_from: Option<String>,
    pub no_discovered_from: bool,
    /// Replaces the body. Applied before the replacements and `append`.
    pub body: Option<String>,
    /// Texts that each occur exactly once in the body, each replaced by the
    /// `replace_new` text at the same position. Applied in order, after
    /// `body` and before `append`.
    pub replace_old: Vec<String>,
    pub replace_new: Vec<String>,
    pub append: Option<String>,
    /// Writes the handoff note (`REQ-HANDOFF`). Applied after `append`.
    pub handoff: Option<String>,
    pub no_handoff: bool,
    /// Skips the closing rules of `REQ-CLOSE-CHECKLIST`.
    pub force: bool,
}

/// Creates a project in `directory`.
pub fn init(directory: &Path, prefix: Option<&str>) -> Result<Initialized> {
    let project = Project::init(directory, prefix)?;
    Ok(Initialized {
        path: project.dir().display().to_string(),
        prefix: project.prefix().to_string(),
        enclosing: project.enclosing_dir().map(|dir| dir.display().to_string()),
    })
}

/// Checks values before loading issues, then relations, then closing rules.
/// Creation cannot force a close.
// @mara implements REQ-SURFACE-PARITY
pub fn create(project: &Project, request: &CreateRequest) -> Result<IssueView> {
    let prefix = project.prefix();
    let now = Timestamp::now();
    check_title(&request.title)?;
    let mut issue = Issue::new(request.title.clone(), now.clone());
    set(&mut issue.status, request.status.as_deref())?;
    set(&mut issue.issue_type, request.issue_type.as_deref())?;
    set(&mut issue.priority, request.priority.as_deref())?;
    request.tags.iter().try_for_each(|tag| check_tag(tag))?;
    issue.tags = distinct(request.tags.clone());
    issue.parent = optional_reference(prefix, "parent", request.parent.as_deref())?;
    issue.blocked_by = references(prefix, "blocked_by", &request.blocked_by)?;
    issue.related = references(prefix, "related", &request.related)?;
    issue.discovered_from = optional_reference(
        prefix,
        "discovered_from",
        request.discovered_from.as_deref(),
    )?;
    issue.body = request.body.as_deref().map(stored).unwrap_or_default();
    if issue.status.is_closed() {
        issue.closed_at = Some(now);
    }
    let files = project.load()?;
    let graph = Graph::new(&files);
    graph.check(None, None, &issue)?;
    lifecycle::refuse_unfinished_creation(&issue)?;
    let file = project.create_checked(&issue)?;
    view_of(&graph, &file)
}

/// Lists issues in the order of `REQ-READY`, with a warning for each
/// skipped file.
// @mara implements REQ-LIST-FILTERS
pub fn list(project: &Project, request: &ListRequest) -> Result<Issues<ListedIssue>> {
    let statuses: Vec<Status> = parse_all(&request.statuses)?;
    let types: Vec<IssueType> = parse_all(&request.types)?;
    let priorities: Vec<Priority> = parse_all(&request.priorities)?;
    // Reject invalid tags even when the project has no issues.
    request
        .tags
        .iter()
        .chain(&request.not_tags)
        .try_for_each(|tag| check_tag(tag))?;
    let parent = request
        .parent
        .as_deref()
        .map(|parent| named(project.prefix(), parent))
        .transpose()?;
    let search = request
        .search
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    let files = project.load()?;
    let graph = Graph::new(&files);
    // Resolve the parent as `show` does (`REQ-LIST-FILTERS`).
    if let Some(parent) = &parent {
        graph.resolve(parent)?;
    }
    let matches = |issue: &Issue| {
        let status = if statuses.is_empty() {
            request.all || !issue.status.is_closed()
        } else {
            statuses.contains(&issue.status)
        };
        status
            && (parent.is_none() || issue.parent == parent)
            && (types.is_empty() || types.contains(&issue.issue_type))
            && (priorities.is_empty() || priorities.contains(&issue.priority))
            && (request.tags.is_empty() || issue.tags.iter().any(|t| request.tags.contains(t)))
            && !issue.tags.iter().any(|t| request.not_tags.contains(t))
    };
    // Readiness is decided before the view, with its scans of the body, is
    // built.
    let issues = graph
        .issues()
        .into_iter()
        .filter(|found| matches(found.issue))
        .filter_map(|found| {
            let excerpt = search
                .as_deref()
                .and_then(|text| body_excerpt(&found.issue.body, text));
            if let Some(text) = &search
                && excerpt.is_none()
                && !found.issue.title.to_lowercase().contains(text)
            {
                return None;
            }
            let not_ready = graph.not_ready(found.id, found.issue);
            (!request.ready || not_ready.is_empty()).then(|| ListedIssue {
                issue: IssueView::with_reasons(&graph, found, not_ready),
                handoff_at: Handoff::of(&found.issue.body).and_then(|note| note.written_at),
                excerpt: excerpt.filter(|hit| !hit.text.is_empty()),
            })
        })
        .collect();
    Ok(Issues {
        issues,
        warnings: warnings(&files, &graph),
    })
}

// @mara implements REQ-LIST-FILTERS
fn body_excerpt(body: &str, search: &str) -> Option<MatchExcerpt> {
    let mut lines = body.split('\n').enumerate();
    let (index, line, offset) = if search.contains('\n') {
        // A literal search can span lines. Show the line where it starts.
        let lower = body.to_lowercase();
        let (before, _) = lower.split_once(search)?;
        let (index, line) = lines.nth(before.matches('\n').count())?;
        (index, line, before.rsplit('\n').next()?.chars().count())
    } else {
        lines.find_map(|(index, line)| {
            let lower = line.to_lowercase();
            let (before, _) = lower.split_once(search)?;
            Some((index, line, before.chars().count()))
        })?
    };
    Some(MatchExcerpt {
        field: MatchField::Body,
        line: index + 1,
        text: excerpt_text(line, offset, search.split('\n').next()?.chars().count()),
    })
}

fn excerpt_text(line: &str, offset: usize, length: usize) -> String {
    const LIMIT: usize = 140;
    let trimmed = line.trim();
    let size = trimmed.chars().count();
    if size <= LIMIT {
        return trimmed.to_owned();
    }

    // Each lowercase character maps back to its source, even when one
    // character expands to several (İ becomes i followed by a dot).
    let mut positions = line
        .chars()
        .enumerate()
        .flat_map(|(i, c)| c.to_lowercase().map(move |_| i));
    let first = positions
        .nth(offset)
        .unwrap_or_else(|| line.chars().count());
    let last = positions
        .take(length.saturating_sub(1))
        .last()
        .unwrap_or(first);
    let margin = line.chars().take_while(|c| c.is_whitespace()).count();
    let center = first.midpoint(last + 1).saturating_sub(margin);
    let start = center.saturating_sub(LIMIT / 2).min(size - LIMIT);
    let mut window: Vec<_> = trimmed.chars().skip(start).take(LIMIT).collect();
    if start > 0 {
        window[0] = '…';
    }
    if start + LIMIT < size {
        window[LIMIT - 1] = '…';
    }
    window.into_iter().collect()
}

/// Shows the named issues in the order requested.
// @mara implements REQ-JSON-OUTPUT
pub fn show(project: &Project, ids: &[String]) -> Result<Issues<IssueDetail>> {
    if ids.is_empty() {
        return Err(Error::usage("name at least one issue to show"));
    }
    let ids = ids
        .iter()
        .map(|id| named(project.prefix(), id))
        .collect::<Result<Vec<_>>>()?;
    let files = project.load()?;
    let graph = Graph::new(&files);
    let issues = ids
        .iter()
        .map(|id| {
            graph
                .resolve(id)
                .map(|found| IssueDetail::of(&graph, found))
        })
        .collect::<Result<_>>()?;
    Ok(Issues {
        issues,
        warnings: warnings(&files, &graph),
    })
}

/// Updates one issue. The whole request is validated before anything is
/// written, and an issue the request leaves unchanged is not rewritten.
/// Report faults in order. Check every value before the
/// project is loaded, then the named issue, the body edits, the relations
/// and the closing rules. Usage errors name the parameters the way
/// `surface` does.
// @mara implements REQ-BODY-EDITS
// @mara implements REQ-SURFACE-PARITY
pub fn update(project: &Project, request: &UpdateRequest, surface: Surface) -> Result<IssueView> {
    let replacements = replacements(request, surface)?;
    let parent = removable("parent", request.parent.as_deref(), request.no_parent)?;
    let discovered_from = removable(
        "discovered_from",
        request.discovered_from.as_deref(),
        request.no_discovered_from,
    )?;
    let handoff = removable("handoff", request.handoff.as_deref(), request.no_handoff)?;
    let prefix = project.prefix();
    if let Some(title) = &request.title {
        check_title(title)?;
    }
    let status = parsed::<Status>(request.status.as_deref())?;
    let issue_type = parsed::<IssueType>(request.issue_type.as_deref())?;
    let priority = parsed::<Priority>(request.priority.as_deref())?;
    // A tag to remove is checked like a tag to add: no readable issue can
    // carry an invalid one, so removing it would silently hide a typo.
    request
        .add_tags
        .iter()
        .chain(&request.remove_tags)
        .try_for_each(|tag| check_tag(tag))?;
    let parent = parent
        .map(|parent| optional_reference(prefix, "parent", parent))
        .transpose()?;
    let add_blocked_by = references(prefix, "blocked_by", &request.add_blocked_by)?;
    let remove_blocked_by = references(prefix, "blocked_by", &request.remove_blocked_by)?;
    let add_related = references(prefix, "related", &request.add_related)?;
    let remove_related = references(prefix, "related", &request.remove_related)?;
    let discovered_from = discovered_from
        .map(|value| optional_reference(prefix, "discovered_from", value))
        .transpose()?;
    // The issue is looked up only once every value is known to be valid, as
    // `list` resolves its parent.
    let id = named(prefix, &request.id)?;
    both("tag", &request.add_tags, &request.remove_tags)?;
    both("blocker", &add_blocked_by, &remove_blocked_by)?;
    both("related issue", &add_related, &remove_related)?;

    let files = project.load()?;
    let graph = Graph::new(&files);
    let found = graph.resolve(&id)?;
    let mut issue = found.issue.clone();
    if let Some(title) = &request.title {
        issue.title.clone_from(title);
    }
    issue.status = status.unwrap_or(issue.status);
    issue.issue_type = issue_type.unwrap_or(issue.issue_type);
    issue.priority = priority.unwrap_or(issue.priority);
    issue.tags.retain(|tag| !request.remove_tags.contains(tag));
    for tag in &request.add_tags {
        if !issue.tags.contains(tag) {
            issue.tags.push(tag.clone());
        }
    }
    if let Some(parent) = parent {
        issue.parent = parent;
    }
    issue
        .blocked_by
        .retain(|blocker| !remove_blocked_by.contains(blocker));
    for blocker in add_blocked_by {
        if !issue.blocked_by.contains(&blocker) {
            issue.blocked_by.push(blocker);
        }
    }
    // A removal that fails on a damaged issue is reported with the other
    // relations, after the body edits.
    let removed: Vec<_> = remove_related
        .iter()
        .map(|other| graph.remove_related(&id, &mut issue, other))
        .collect();
    for other in &add_related {
        graph.add_related(&id, &mut issue, other);
    }
    if let Some(discovered_from) = discovered_from {
        issue.discovered_from = discovered_from;
    }
    edit_body(&mut issue.body, request, &replacements, handoff)?;
    graph.check(Some(&id), Some(found.issue), &issue)?;
    let mut others = Vec::new();
    for removed in removed {
        others.extend(removed?);
    }

    // Check the named issue first. All comparisons precede the first rename
    // (`ADR-WRITE-LOCK`).
    let mut changes = Vec::new();
    if issue != *found.issue {
        changes.push((found.file, issue, request.force));
    }
    for (other, changed) in others {
        changes.push((other.file, changed, false));
    }
    let paths: Vec<_> = changes
        .iter()
        .map(|(file, _, _)| file.path.clone())
        .collect();
    let written = paths.into_iter().zip(project.save_all(&files, changes)?);
    // The result describes the project as written, without loading it again:
    // a hand-edited issue can name itself as blocker, and its readiness then
    // depends on its own new status (`REQ-JSON-OUTPUT`).
    let mut files = files;
    for (path, file) in written {
        if let Some(slot) = files.iter_mut().find(|slot| slot.path == path) {
            *slot = file;
        }
    }
    let graph = Graph::new(&files);
    Ok(IssueView::of(&graph, graph.resolve(&id)?))
}

/// Deletes an issue and returns it as it was.
pub fn delete(project: &Project, id: &str) -> Result<IssueView> {
    let id = named(project.prefix(), id)?;
    let files = project.load()?;
    let graph = Graph::new(&files);
    let view = IssueView::of(&graph, graph.resolve(&id)?);
    project.delete(&graph, &id)?;
    Ok(view)
}

/// Checks the project that `directory` is in and, with `fix`, first moves
/// misplaced files and deletes leftover temporary files. Taking a directory
/// lets the check report invalid configuration as a finding.
// @mara implements REQ-CHECK
pub fn check(directory: &Path, fix: bool) -> Result<Checked> {
    Ok(Checked {
        findings: Project::check(directory, fix)?,
    })
}

/// The agent guide for `surface` when a project is found from `directory`,
/// and `None` otherwise. A project whose configuration is invalid still
/// counts as found, because the guide does not depend on it.
// @mara implements REQ-AGENT-GUIDE
pub fn guide(directory: &Path, surface: Surface) -> Result<Guide> {
    let found = match Project::discover(directory) {
        Ok(_) => true,
        Err(error) => match error.code {
            ErrorCode::InvalidConfig => true,
            ErrorCode::ProjectNotFound => false,
            _ => return Err(error),
        },
    };
    Ok(Guide {
        guide: found.then(|| crate::guide::render(surface)),
    })
}

impl IssueView {
    fn new(graph: &Graph, id: &Id, issue: &Issue, path: &Path) -> Self {
        Self::build(graph, id, issue, path, graph.not_ready(id, issue))
    }

    /// The view with `not_ready`, which must be what [`Graph::not_ready`]
    /// returns for the issue.
    fn with_reasons(graph: &Graph, found: IssueRef, not_ready: Vec<NotReady>) -> Self {
        Self::build(graph, found.id, found.issue, &found.file.path, not_ready)
    }

    fn build(graph: &Graph, id: &Id, issue: &Issue, path: &Path, not_ready: Vec<NotReady>) -> Self {
        Self {
            id: id.clone(),
            title: issue.title.clone(),
            status: issue.status,
            issue_type: issue.issue_type,
            priority: issue.priority,
            tags: issue.tags.clone(),
            parent: issue.parent.clone(),
            blocked_by: issue.blocked_by.clone(),
            related: issue.related.clone(),
            discovered_from: issue.discovered_from.clone(),
            created_at: issue.created_at.clone(),
            closed_at: issue.closed_at.clone(),
            path: path.display().to_string(),
            checklist: issue.checklist(),
            child_counts: graph.child_counts(id),
            ready: not_ready.is_empty(),
            not_ready,
        }
    }

    fn of(graph: &Graph, found: IssueRef) -> Self {
        Self::new(graph, found.id, found.issue, &found.file.path)
    }
}

impl IssueDetail {
    fn of(graph: &Graph, found: IssueRef) -> Self {
        let reverse = graph.reverse(found.id);
        let ids = |issues: Vec<IssueRef>| issues.into_iter().map(|r| r.id.clone()).collect();
        Self {
            issue: IssueView::of(graph, found),
            body: found.issue.body.clone(),
            handoff: Handoff::of(&found.issue.body),
            children: ids(reverse.children),
            blocks: ids(reverse.blocks),
            related_from: ids(reverse.related_from),
            discovered: ids(reverse.discovered),
        }
    }
}

/// The view of a file that an operation has just written.
fn view_of(graph: &Graph, file: &IssueFile) -> Result<IssueView> {
    match (&file.id, &file.issue) {
        (Some(id), Some(issue)) => Ok(IssueView::new(graph, id, issue, &file.path)),
        _ => Err(file.unreadable()),
    }
}

/// A warning for each file that listings skip: unreadable files, and both
/// files of an ID present in `.zban/` and `.zban/archive/`.
// @mara implements REQ-DAMAGED-DATA
fn warnings(files: &[IssueFile], graph: &Graph) -> Vec<Warning> {
    let mut warnings = Vec::new();
    for file in files {
        let path = file.path.display().to_string();
        if file.issue.is_none() {
            let problem = file.problems.iter().find(|problem| problem.code.is_error());
            warnings.push(Warning {
                code: problem.map_or(ProblemCode::Unparseable, |problem| problem.code),
                path: path.clone(),
                message: problem.map_or_else(
                    || "the file cannot be read".to_owned(),
                    |problem| problem.message.clone(),
                ),
            });
        }
        if let Some(id) = &file.id
            && matches!(graph.get(id), Some(Entry::Ambiguous))
        {
            warnings.push(Warning {
                code: ProblemCode::DuplicateId,
                path,
                message: format!("{id} names a file in both .zban/ and .zban/archive/"),
            });
        }
    }
    warnings
}

/// The texts to replace in the body, paired with their replacements by
/// position. Fails with `usage` when the counts differ.
fn replacements(request: &UpdateRequest, surface: Surface) -> Result<Vec<(&str, &str)>> {
    if request.replace_old.len() != request.replace_new.len() {
        return Err(Error::usage(match surface {
            Surface::Cli => "give each --replace-old exactly one --replace-new, in the same order",
            Surface::Mcp => {
                "give each `replace_old` text exactly one `replace_new` text, at the same position"
            }
        }));
    }
    let pairs = request.replace_old.iter().zip(&request.replace_new);
    Ok(pairs
        .map(|(old, new)| (old.as_str(), new.as_str()))
        .collect())
}

/// The change to an optional value that an update sets with `key` or
/// removes with `no_<key>`: `Some(None)` removes it. Fails with `usage` when
/// both are given, which the command line already rejects while parsing.
fn removable<'a>(
    key: &str,
    value: Option<&'a str>,
    remove: bool,
) -> Result<Option<Option<&'a str>>> {
    match (value, remove) {
        (Some(_), true) => Err(Error::usage(format!(
            "`{key}` and `no_{key}` exclude each other"
        ))),
        (_, true) => Ok(Some(None)),
        (value, false) => Ok(value.map(Some)),
    }
}

/// Applies the body edits in order: the new body of `request`, the
/// `replacements`, the text `request` appends, then the `handoff` change.
// @mara implements REQ-BODY-EDITS
fn edit_body(
    body: &mut String,
    request: &UpdateRequest,
    replacements: &[(&str, &str)],
    handoff: Option<Option<&str>>,
) -> Result<()> {
    if let Some(text) = &request.body {
        *body = stored(text);
    }
    for (old, new) in replacements {
        *body = replace_once(body, old, new)?;
    }
    if let Some(text) = &request.append {
        *body = joined(body, text);
    }
    match handoff {
        Some(Some(text)) => *body = handoff::write(body, text, &Timestamp::now())?,
        Some(None) => *body = handoff::remove(body)?,
        None => {}
    }
    Ok(())
}

/// Replaces the one occurrence of `old` in `body` with `new`. Fails with
/// `text_not_found` or `text_ambiguous` otherwise; overlapping occurrences
/// count separately.
fn replace_once(body: &str, old: &str, new: &str) -> Result<String> {
    let Some(first) = old.chars().next() else {
        return Err(Error::usage("the text to replace must not be empty"));
    };
    let Some(at) = body.find(old) else {
        return Err(Error::new(
            ErrorCode::TextNotFound,
            format!("the body does not contain {old:?}"),
        ));
    };
    if body[at + first.len_utf8()..].contains(old) {
        return Err(Error::new(
            ErrorCode::TextAmbiguous,
            format!(
                "the body contains {old:?} more than once; include more of the surrounding text"
            ),
        ));
    }
    Ok(format!("{}{new}{}", &body[..at], &body[at + old.len()..]))
}

/// Fails with `usage` when a request both adds and removes one value.
fn both<T: PartialEq + fmt::Display>(what: &str, add: &[T], remove: &[T]) -> Result<()> {
    match add.iter().find(|value| remove.contains(value)) {
        Some(value) => Err(Error::usage(format!(
            "the {what} {value} is both added and removed"
        ))),
        None => Ok(()),
    }
}

/// Parses a vocabulary word into `slot` when one is given.
fn set<T: FromStr<Err = Error>>(slot: &mut T, value: Option<&str>) -> Result<()> {
    if let Some(value) = value {
        *slot = value.parse()?;
    }
    Ok(())
}

/// Parses a vocabulary word when one is given.
fn parsed<T: FromStr<Err = Error>>(value: Option<&str>) -> Result<Option<T>> {
    value.map(str::parse).transpose()
}

fn parse_all<T: FromStr<Err = Error>>(values: &[String]) -> Result<Vec<T>> {
    values.iter().map(|value| value.parse()).collect()
}

/// The issue an operation acts on. Fails with `not_found` for a value that
/// cannot be an ID.
fn named(prefix: &Prefix, value: &str) -> Result<Id> {
    Id::parse_input(prefix, value).ok_or_else(|| {
        Error::new(
            ErrorCode::NotFound,
            format!("issue {value:?} does not exist: IDs look like {prefix}-a1b2c3"),
        )
    })
}

/// A relation value. Fails with `invalid_reference` for a value that cannot
/// be an ID; [`Graph::check`] rejects IDs of unknown issues.
fn reference(prefix: &Prefix, key: &str, value: &str) -> Result<Id> {
    Id::parse_input(prefix, value).ok_or_else(|| {
        Error::new(
            ErrorCode::InvalidReference,
            format!("`{key}` names {value:?}, which is not an issue ID with prefix `{prefix}`"),
        )
    })
}

fn optional_reference(prefix: &Prefix, key: &str, value: Option<&str>) -> Result<Option<Id>> {
    value.map(|value| reference(prefix, key, value)).transpose()
}

/// Distinct relation values, in the order first given.
fn references(prefix: &Prefix, key: &str, values: &[String]) -> Result<Vec<Id>> {
    let ids = values
        .iter()
        .map(|value| reference(prefix, key, value))
        .collect::<Result<Vec<_>>>()?;
    Ok(distinct(ids))
}

fn distinct<T: PartialEq>(values: Vec<T>) -> Vec<T> {
    let mut kept = Vec::with_capacity(values.len());
    for value in values {
        if !kept.contains(&value) {
            kept.push(value);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    // @mara verifies REQ-LIST-FILTERS
    #[test]
    fn excerpts_center_the_match_in_the_original_line() {
        let text = |line: &str| body_excerpt(line, "café").unwrap().text;
        let tail = "🦀".repeat(200);
        let head = "İ".repeat(200);
        assert_eq!(
            text(&format!("CAFÉ{tail}")),
            format!("CAFÉ{}…", "🦀".repeat(135))
        );
        assert_eq!(
            text(&format!("  {head}CaFé{tail}  ")),
            format!("…{}CaFé{}…", "İ".repeat(67), "🦀".repeat(67))
        );
        assert_eq!(
            text(&format!("{head}Café")),
            format!("…{}Café", "İ".repeat(135))
        );
        let exact = format!("Café{}", "界".repeat(136));
        assert_eq!(text(&exact), exact);
    }

    // @mara verifies REQ-LIST-FILTERS
    #[test]
    fn a_multiline_search_shows_where_the_match_starts() {
        let body = "first\nnot here\nİstanbul first\nsecond\n";
        let excerpt = body_excerpt(body, "first\nsecond").unwrap();
        assert_eq!(excerpt.line, 3);
        assert_eq!(excerpt.text, "İstanbul first");
    }

    #[test]
    fn replacements_need_exactly_one_occurrence() {
        assert_eq!(
            replace_once("- [ ] a\n", "[ ]", "[x]").unwrap(),
            "- [x] a\n"
        );
        assert_eq!(replace_once("é é\n", "é ", "e ").unwrap(), "e é\n");
        let code = |old: &str| replace_once("aaa b b\n", old, "x").unwrap_err().code;
        assert_eq!(code("c"), ErrorCode::TextNotFound);
        assert_eq!(code("b"), ErrorCode::TextAmbiguous);
        assert_eq!(code("aa"), ErrorCode::TextAmbiguous, "overlapping");
        assert_eq!(code(""), ErrorCode::Usage);
    }

    #[test]
    fn appending_joins_after_one_blank_line() {
        let append = |body: &str, text: &str| {
            let mut body = body.to_owned();
            let request = UpdateRequest {
                append: Some(text.into()),
                ..Default::default()
            };
            edit_body(&mut body, &request, &[], None).unwrap();
            body
        };
        assert_eq!(append("a\n", "b"), "a\n\nb\n");
        assert_eq!(append("a", "b\n\n"), "a\n\nb\n");
        assert_eq!(append("a\n\n\n", "b"), "a\n\nb\n");
        assert_eq!(append("", "b"), "b\n");
        assert_eq!(append("a\n", ""), "a\n");
    }
}
