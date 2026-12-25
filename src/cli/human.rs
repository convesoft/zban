//! Output for humans, printed without `--json`.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use zban::operations::{Initialized, IssueDetail, IssueView, ListedIssue};
use zban::{Finding, Id, Timestamp};

/// The line printed by `init`, and a note naming the enclosing project of a
/// nested one (`REQ-ONE-FILE`).
pub fn initialized(initialized: &Initialized) -> String {
    let mut text = format!(
        "Created {} with ID prefix {}\n",
        initialized.path, initialized.prefix
    );
    if let Some(enclosing) = &initialized.enclosing {
        let _ = writeln!(
            text,
            "note: the new project is nested inside the project at {enclosing}; \
             commands run in the new project no longer see it"
        );
    }
    text
}

/// The line printed after a mutation, such as `Created zb-a1b2c3: Title`.
pub fn changed(verb: &str, issue: &IssueView) -> String {
    format!("{verb} {}: {}\n", issue.id, issue.title)
}

/// One row per issue, followed by its search excerpt when present.
// @mara implements REQ-CLOSE-CHECKLIST
// @mara implements REQ-LIST-FILTERS
pub fn list(issues: &[ListedIssue]) -> String {
    if issues.is_empty() {
        return "No issues.\n".to_owned();
    }
    let mut text = String::new();
    for listed in issues {
        let issue = &listed.issue;
        let _ = write!(
            text,
            "{}  {:<11}  {:<8}  {:<7}  {}",
            issue.id,
            issue.status.as_str(),
            issue.priority.as_str(),
            issue.issue_type.as_str(),
            issue.title
        );
        if issue.checklist.total > 0 {
            let _ = write!(
                text,
                "  [{}/{}]",
                issue.checklist.checked, issue.checklist.total
            );
        }
        if issue.child_counts.total > 0 {
            let _ = write!(
                text,
                "  children {}/{} closed",
                issue.child_counts.closed, issue.child_counts.total
            );
        }
        if let Some(written_at) = &listed.handoff_at {
            let _ = write!(text, "  handoff {}", age(written_at));
        }
        text.push('\n');
        if let Some(excerpt) = &listed.excerpt {
            let _ = writeln!(text, "  {}", excerpt.text);
        }
    }
    text
}

/// Each issue's fields, one per line, followed by its body. Issues are
/// separated by a blank line.
pub fn show(issues: &[IssueDetail]) -> String {
    let shown: Vec<_> = issues.iter().map(detail).collect();
    shown.join("\n")
}

// @mara implements REQ-HANDOFF
fn detail(detail: &IssueDetail) -> String {
    let issue = &detail.issue;
    let mut text = format!("{}: {}\n", issue.id, issue.title);
    let mut field = |key: &str, value: &str| {
        if !value.is_empty() {
            let _ = writeln!(text, "{key}: {value}");
        }
    };
    let ids = |ids: &[Id]| ids.iter().map(Id::as_str).collect::<Vec<_>>().join(", ");
    field("status", issue.status.as_str());
    field("type", issue.issue_type.as_str());
    field("priority", issue.priority.as_str());
    field("tags", &issue.tags.join(", "));
    field("parent", issue.parent.as_ref().map_or("", Id::as_str));
    field("blocked_by", &ids(&issue.blocked_by));
    field("related", &ids(&issue.related));
    field(
        "discovered_from",
        issue.discovered_from.as_ref().map_or("", Id::as_str),
    );
    field("children", &ids(&detail.children));
    field("blocks", &ids(&detail.blocks));
    field("related_from", &ids(&detail.related_from));
    field("discovered", &ids(&detail.discovered));
    field("created_at", issue.created_at.as_str());
    field(
        "closed_at",
        issue.closed_at.as_ref().map_or("", |t| t.as_str()),
    );
    if let Some(handoff) = &detail.handoff {
        let written = handoff.written_at.as_ref().map_or_else(
            || "time unknown".to_owned(),
            |time| format!("{time}, {}", age(time)),
        );
        field("handoff", &written);
    }
    if issue.checklist.total > 0 {
        let progress = format!(
            "{}/{} checked",
            issue.checklist.checked, issue.checklist.total
        );
        field("checklist", &progress);
    }
    if issue.child_counts.total > 0 {
        let progress = format!(
            "{}/{} closed",
            issue.child_counts.closed, issue.child_counts.total
        );
        field("child_counts", &progress);
    }
    let reasons: Vec<_> = issue.not_ready.iter().map(ToString::to_string).collect();
    let ready = if issue.ready {
        "yes".to_owned()
    } else {
        format!("no ({})", reasons.join(", "))
    };
    field("ready", &ready);
    field("path", &issue.path);
    if !detail.body.is_empty() {
        text.push('\n');
        text.push_str(&detail.body);
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}

/// How long ago `time` was, such as `3 hours ago`.
fn age(time: &Timestamp) -> String {
    let seconds = Timestamp::now().unix().saturating_sub(time.unix());
    let (count, unit) = match seconds {
        0..60 => return "just now".to_owned(),
        60..3_600 => (seconds / 60, "minute"),
        3_600..86_400 => (seconds / 3_600, "hour"),
        _ => (seconds / 86_400, "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{plural} ago")
}

/// One line per finding: `<path>: <severity>: <message> [<code>]`, with the
/// path relative to the working directory when it lies below it. A clean
/// check prints `No problems found.` (`REQ-CHECK`).
// @mara implements REQ-CHECK
pub fn findings(findings: &[Finding]) -> String {
    if findings.is_empty() {
        return "No problems found.\n".to_owned();
    }
    // Finding paths are canonical, so compare them with the canonical
    // working directory.
    let cwd = std::env::current_dir().and_then(fs::canonicalize).ok();
    let mut text = String::new();
    for finding in findings {
        let path = Path::new(&finding.path);
        let shown = cwd
            .as_deref()
            .and_then(|cwd| path.strip_prefix(cwd).ok())
            .unwrap_or(path);
        let _ = writeln!(
            text,
            "{}: {}: {} [{}]",
            shown.display(),
            finding.severity,
            finding.message,
            finding.code
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    // @mara verifies REQ-HANDOFF
    #[test]
    fn age_counts_whole_units() {
        const MINUTE: u64 = 60;
        const HOUR: u64 = 60 * MINUTE;
        const DAY: u64 = 24 * HOUR;
        // Each time lies well inside its unit, because the clock moves on
        // between taking the time and computing its age.
        for (seconds, expected) in [
            (15, "just now"),
            (MINUTE + 15, "1 minute ago"),
            (5 * MINUTE + 15, "5 minutes ago"),
            (HOUR + 20 * MINUTE, "1 hour ago"),
            (5 * HOUR + 20 * MINUTE, "5 hours ago"),
            (DAY + 8 * HOUR, "1 day ago"),
            (5 * DAY + 8 * HOUR, "5 days ago"),
        ] {
            let time = Timestamp::from_unix(Timestamp::now().unix() - seconds);
            assert_eq!(age(&time), expected, "{seconds} seconds");
        }
    }
}
