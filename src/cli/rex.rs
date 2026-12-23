use crate::browser;
use crate::error::{IssueJumperError, Result};
use crate::jump::{JumpOptions, resolve_jump};

use super::parse_jump_args;

pub fn run(args: &[String]) -> Result<()> {
    run_with_opener(args, browser::open_url_via_rex)
}

fn run_with_opener<F>(args: &[String], opener: F) -> Result<()>
where
    F: FnOnce(&str, Option<&str>) -> Result<()>,
{
    let (client, jump_args) = split_client_arg(args)?;
    let parsed = parse_jump_args(&jump_args)?;
    let result = resolve_jump(JumpOptions {
        repo: parsed.repo,
        rule_name: parsed.rule,
        platform_override: parsed.platform,
    })?;
    opener(&result.url, client.as_deref())?;
    println!("{}", result.url);
    Ok(())
}

fn split_client_arg(args: &[String]) -> Result<(Option<String>, Vec<String>)> {
    let mut client = None;
    let mut rest = Vec::new();
    let mut iter = args.iter();

    while let Some(arg) = iter.next() {
        if arg == "--client" {
            client = Some(
                iter.next()
                    .ok_or_else(|| {
                        IssueJumperError::Usage("--client requires a value".to_string())
                    })?
                    .clone(),
            );
        } else {
            rest.push(arg.clone());
        }
    }

    Ok((client, rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn opens_resolved_url_through_rex() {
        let repo = temp_repo("rex-open");
        git(&repo, ["init"]);
        git(&repo, ["checkout", "-b", "feature/GH-123"]);
        git(
            &repo,
            ["remote", "add", "origin", "git@github.com:owner/repo.git"],
        );
        let args = vec!["--repo".to_string(), repo.display().to_string()];
        let mut opened = None;

        run_with_opener(&args, |url, client| {
            opened = Some((url.to_string(), client.map(str::to_string)));
            Ok(())
        })
        .unwrap();

        assert_eq!(
            opened,
            Some(("https://github.com/owner/repo/issues/123".to_string(), None))
        );
    }

    #[test]
    fn forwards_client_argument_to_rex_opener() {
        let repo = temp_repo("rex-client");
        git(&repo, ["init"]);
        git(&repo, ["checkout", "-b", "feature/GH-456"]);
        git(
            &repo,
            ["remote", "add", "origin", "git@github.com:owner/repo.git"],
        );
        let args = vec![
            "--repo".to_string(),
            repo.display().to_string(),
            "--client".to_string(),
            "macbook".to_string(),
        ];
        let mut opened = None;

        run_with_opener(&args, |url, client| {
            opened = Some((url.to_string(), client.map(str::to_string)));
            Ok(())
        })
        .unwrap();

        assert_eq!(
            opened,
            Some((
                "https://github.com/owner/repo/issues/456".to_string(),
                Some("macbook".to_string())
            ))
        );
    }

    #[test]
    fn rejects_missing_client_value() {
        let err = run(&["--client".to_string()]).unwrap_err();
        assert!(matches!(err, IssueJumperError::Usage(_)));
    }

    #[test]
    fn rejects_unknown_rex_argument() {
        let err = run(&["--bad".to_string()]).unwrap_err();
        assert!(matches!(err, IssueJumperError::Usage(_)));
    }

    #[test]
    fn propagates_rex_opener_error() {
        let repo = temp_repo("rex-error");
        git(&repo, ["init"]);
        git(&repo, ["checkout", "-b", "feature/GH-123"]);
        git(
            &repo,
            ["remote", "add", "origin", "git@github.com:owner/repo.git"],
        );
        let args = vec!["--repo".to_string(), repo.display().to_string()];

        let err = run_with_opener(&args, |_, _| {
            Err(IssueJumperError::BrowserOpenFailed(
                "rex failed".to_string(),
            ))
        })
        .unwrap_err();

        assert!(
            matches!(err, IssueJumperError::BrowserOpenFailed(message) if message == "rex failed")
        );
    }

    fn temp_repo(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("issue-jumper-cli-{label}-{nonce}"))
    }

    fn git<const N: usize>(repo: &Path, args: [&str; N]) {
        fs::create_dir_all(repo).unwrap();
        let status = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }
}
