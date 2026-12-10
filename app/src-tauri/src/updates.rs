//! Asks GitHub for the latest published release. Nothing is downloaded or installed, and the
//! request carries no information beyond the app version in the User-Agent.

use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const LATEST: &str = "https://api.github.com/repos/DonQuinleone/wyvern-ddp/releases/latest";
pub const RELEASES: &str = "https://github.com/DonQuinleone/wyvern-ddp/releases";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    pub current: String,
    pub latest: Option<String>,
    pub newer: bool,
    pub url: String,
    /// Why there is no answer, when there is none.
    pub problem: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

/// Numeric parts of a version such as `v1.2.10`, with whether it is a pre-release.
fn parse(v: &str) -> (Vec<u64>, bool) {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let v = v.split('+').next().unwrap_or_default();
    let (core, pre) = v.split_once('-').map_or((v, false), |(c, _)| (c, true));
    let mut parts: Vec<u64> = core.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    while parts.last() == Some(&0) {
        parts.pop();
    }
    (parts, pre)
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let (a, a_pre) = parse(latest);
    let (b, b_pre) = parse(current);
    a > b || (a == b && b_pre && !a_pre)
}

// ring is deprecated in rustls only for lacking post-quantum key exchange, which an anonymous
// version lookup does not need; aws-lc-rs would add a large C and assembly build.
#[allow(deprecated)]
fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(format!("Wyvern-DDP/{}", env!("CARGO_PKG_VERSION")))
        .http_status_as_error(false)
        .build()
        .new_agent()
}

pub fn check() -> UpdateCheck {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let mut out = UpdateCheck {
        current: current.clone(),
        latest: None,
        newer: false,
        url: RELEASES.into(),
        problem: None,
    };
    let response = agent()
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call();
    let mut response = match response {
        Ok(r) => r,
        Err(e) => {
            out.problem = Some(format!(
                "GitHub could not be reached. Check the internet connection and try again. ({e})"
            ));
            return out;
        }
    };
    let status = response.status().as_u16();
    match status {
        200 => {}
        404 => {
            out.problem = Some(
                "No release has been published yet, or the release page is not public.".into(),
            );
            return out;
        }
        403 | 429 => {
            out.problem = Some("GitHub is limiting requests just now. Try again later.".into());
            return out;
        }
        _ => {
            out.problem = Some(format!("GitHub answered with status {status}."));
            return out;
        }
    }
    let body = response.body_mut().read_to_string();
    match body
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_str::<Release>(&b).map_err(|e| e.to_string()))
    {
        Ok(r) => {
            out.newer = is_newer(&r.tag_name, &current);
            out.latest = Some(r.tag_name.trim_start_matches(['v', 'V']).to_string());
            out.url = r.html_url;
        }
        Err(e) => out.problem = Some(format!("GitHub's answer could not be read. ({e})")),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.1.10", "0.1.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.2.0", "0.2.0-beta.1"));
        assert!(!is_newer("0.2.0-beta.1", "0.2.0"));
        assert!(!is_newer("0.2.0+build.5", "0.2.0"));
    }
}
