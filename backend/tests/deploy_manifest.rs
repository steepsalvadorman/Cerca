//! The deploy manifest must declare every environment variable the server
//! reads (GAP-112).
//!
//! The deploy manifest (`fly.toml` today, `render.yaml` when this test was
//! written) is edited by hand. `GOOGLE_CLIENT_IDS` was read by
//! `AppConfig::from_env` but omitted from the manifest, so the deployed server booted with
//! `UnconfiguredIdentityVerifier` and answered 503 to *every* call to
//! `/auth/google`: the "Continuar con Google" button was dead in
//! production, and nothing failed loudly enough to say so. A missing
//! variable is not a crash — it is a silently disabled feature.
//!
//! The list below is maintained by hand on purpose. `AppConfig::from_env`
//! reads these names as string literals; there is no registry to
//! introspect, and a generated list would simply mirror whatever the code
//! already does, which is the bug. Adding a variable to `config.rs`
//! without adding it here fails this test, and the fix is to decide
//! deliberately whether the deployment needs it.
//!
//! On Fly.io a variable reaches the server one of two ways: a plain value
//! under `[env]` in `fly.toml`, or a secret set with `fly secrets set`.
//! Secrets cannot live in the file, so `fly.toml` lists their names in
//! `# secret (required): NAME` comments, and the deploy workflow refuses to
//! deploy while a required one is missing on the app. Either way counts as
//! declared here.

use std::path::Path;

/// Every variable the server reads from the environment, with whether a
/// deploy can function without it and which file reads it.
struct ConfigVar {
    name: &'static str,
    /// `true` when the server still works with the variable unset — the
    /// feature it powers degrades instead of disappearing. Those are
    /// allowed to be absent from the manifest, but the ones that are
    /// present must be real.
    optional: bool,
    /// Where the read lives, so a rename cannot leave a stale entry that
    /// makes the manifest check pass vacuously.
    read_in: &'static str,
}

const CONFIG_VARS: &[ConfigVar] = &[
    ConfigVar { name: "DATABASE_URL", optional: false, read_in: "src/config.rs" },
    ConfigVar { name: "JWT_SECRET", optional: false, read_in: "src/config.rs" },
    ConfigVar { name: "PORT", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "APP_ENV", optional: true, read_in: "src/config.rs" },
    // Read by the tracing subscriber in `main`, not by `AppConfig`.
    ConfigVar { name: "RUST_LOG", optional: true, read_in: "src/main.rs" },
    ConfigVar { name: "CORS_ALLOWED_ORIGINS", optional: true, read_in: "src/config.rs" },
    // Required in practice: unset means /auth/google answers 503, so the
    // only password-less way in is gone. This is the variable whose
    // absence went unnoticed.
    ConfigVar { name: "GOOGLE_CLIENT_IDS", optional: false, read_in: "src/config.rs" },
    ConfigVar { name: "S3_ENDPOINT", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "S3_REGION", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "S3_ACCESS_KEY_ID", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "S3_SECRET_ACCESS_KEY", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "S3_BUCKET", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "PAYMENTS_MODE", optional: true, read_in: "src/config.rs" },
    // Only needed with PAYMENTS_MODE=culqi (main refuses to boot without them then).
    ConfigVar { name: "CULQI_SECRET_KEY", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "CULQI_PUBLIC_KEY", optional: true, read_in: "src/config.rs" },
    ConfigVar { name: "TRUSTED_PROXY_HOPS", optional: true, read_in: "src/config.rs" },
    // Required in practice, like GOOGLE_CLIENT_IDS: unset, the server runs
    // but sends no push notifications at all (MVP-01), and nothing else
    // would say so.
    ConfigVar { name: "FCM_SERVICE_ACCOUNT_JSON", optional: false, read_in: "src/config.rs" },
    // `main` refuses to start in production without these two: password
    // recovery and the complaint copies would silently not be sent.
    ConfigVar { name: "RESEND_API_KEY", optional: false, read_in: "src/config.rs" },
    ConfigVar { name: "EMAIL_FROM", optional: false, read_in: "src/config.rs" },
    // Without it no one on the team receives the Libro de Reclamaciones
    // sheets, which must be answered within 15 business days.
    ConfigVar { name: "COMPLAINTS_INBOX", optional: false, read_in: "src/config.rs" },
    // The `?token=` of the Culqi webhook URL. Not what makes the webhook
    // safe (each charge is read back from Culqi), but without it anyone can
    // make the server call Culqi.
    ConfigVar { name: "CULQI_WEBHOOK_SECRET", optional: false, read_in: "src/config.rs" },
    // Falls back to COMPLAINTS_INBOX.
    ConfigVar { name: "REPORTS_INBOX", optional: true, read_in: "src/config.rs" },
];

fn fly_manifest() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fly.toml");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}

/// The `KEY = "value"` pairs of the `[env]` table, in file order.
fn env_table(manifest: &str) -> Vec<(String, String)> {
    let mut in_env = false;
    let mut pairs = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_env = line == "[env]";
            continue;
        }
        if !in_env || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            pairs.push((key.trim().to_string(), value.trim().trim_matches('"').to_string()));
        }
    }
    pairs
}

/// Names listed as `# secret (required): NAME` or `# secret (optional): NAME`.
fn declared_secrets(manifest: &str) -> Vec<(String, bool)> {
    manifest
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("# secret (")?;
            let (kind, name) = rest.split_once("):")?;
            Some((name.trim().to_string(), kind == "required"))
        })
        .collect()
}

fn manifest_declares(manifest: &str, name: &str) -> bool {
    env_table(manifest).iter().any(|(key, _)| key == name)
        || declared_secrets(manifest).iter().any(|(secret, _)| secret == name)
}

/// The regression test for GAP-112 itself.
#[test]
fn every_required_env_var_is_declared_in_the_deploy_manifest() {
    let manifest = fly_manifest();

    let missing: Vec<&str> = CONFIG_VARS
        .iter()
        .filter(|var| !var.optional)
        .filter(|var| !manifest_declares(&manifest, var.name))
        .map(|var| var.name)
        .collect();

    assert!(
        missing.is_empty(),
        "fly.toml does not declare {missing:?}. The server reads these on every boot, \
         and an unset variable does not crash it — it silently disables the feature it \
         powers. Add them under [env], or as a `# secret (required): NAME` line if secret."
    );
}

/// A secret the server cannot boot or work without must be marked
/// required, so the deploy workflow checks it exists before deploying.
#[test]
fn every_required_secret_is_marked_required() {
    let secrets = declared_secrets(&fly_manifest());
    for var in CONFIG_VARS.iter().filter(|var| !var.optional) {
        if let Some((_, required)) = secrets.iter().find(|(name, _)| name == var.name) {
            assert!(required, "{} is required by the server but marked optional in fly.toml", var.name);
        }
    }
    assert!(!secrets.is_empty(), "no `# secret (…)` lines found in fly.toml — was it reshaped?");
}

/// The other direction: a manifest entry the code never reads is either a
/// leftover or a typo, and either way it misleads the next person
/// debugging a deploy.
#[test]
fn the_deploy_manifest_declares_no_variable_the_server_ignores() {
    let manifest = fly_manifest();
    let known: Vec<&str> = CONFIG_VARS.iter().map(|v| v.name).collect();

    let declared: Vec<String> = env_table(&manifest)
        .into_iter()
        .map(|(key, _)| key)
        .chain(declared_secrets(&manifest).into_iter().map(|(name, _)| name))
        .collect();

    assert!(!declared.is_empty(), "no env vars found in fly.toml — was it reshaped?");

    let unknown: Vec<&String> = declared
        .iter()
        .filter(|name| !known.contains(&name.as_str()))
        .collect();

    assert!(
        unknown.is_empty(),
        "fly.toml declares {unknown:?}, which nothing in AppConfig::from_env reads. \
         Remove it, or add it to CONFIG_VARS in this test if the code does read it."
    );
}

/// Keeps `CONFIG_VARS` honest: every name in it must appear in the source
/// file recorded as reading it, so a renamed variable cannot leave a stale
/// entry that keeps the manifest check passing for the wrong reason.
#[test]
fn the_expected_variable_list_matches_the_config_source() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

    for var in CONFIG_VARS {
        let source = std::fs::read_to_string(manifest_dir.join(var.read_in))
            .unwrap_or_else(|e| panic!("could not read {}: {e}", var.read_in));

        assert!(
            source.contains(&format!("\"{}\"", var.name)),
            "{name} is listed here as read by {file}, but that file never mentions it. \
             Either it was renamed or this list is stale — and a stale list would make the \
             manifest check pass vacuously.",
            name = var.name,
            file = var.read_in
        );
    }

    // `PORT` is documented in fly.toml as intentionally absent (the server
    // default matches `internal_port`), so make sure nobody "fixes" that by
    // deleting the exemption silently.
    assert!(
        !manifest_declares(&fly_manifest(), "PORT"),
        "PORT is deliberately not declared — the server defaults to 8080, the internal_port \
         in fly.toml. If that changed, update both together."
    );
}

/// The committed manifest is what production runs. It must turn the
/// production guards on and must never ship simulated payments: with
/// `APP_ENV` missing and `PAYMENTS_MODE=fake`, any technician could mint
/// free credits and the demo-password and test-key refusals were skipped.
#[test]
fn the_deploy_manifest_runs_in_production_mode_with_real_payments() {
    let env = env_table(&fly_manifest());
    let value_of = |key: &str| env.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());

    assert_eq!(value_of("APP_ENV").as_deref(), Some("production"), "fly.toml must set APP_ENV = \"production\"");
    let payments = value_of("PAYMENTS_MODE");
    assert_ne!(payments.as_deref(), Some("fake"), "fly.toml must not deploy PAYMENTS_MODE = \"fake\"");
    assert!(payments.is_some(), "fly.toml must declare PAYMENTS_MODE explicitly");
}

/// The rate limiter keeps its counters in memory, so the service must run
/// on exactly one always-on machine, and the server must sit behind
/// exactly the one proxy hop `TRUSTED_PROXY_HOPS` says.
#[test]
fn the_deploy_manifest_keeps_one_always_on_machine_behind_one_proxy() {
    let manifest = fly_manifest();
    assert!(manifest.contains("auto_stop_machines = \"off\""), "a stopped machine means a cold start");
    assert!(manifest.contains("min_machines_running = 1"));
    assert!(manifest.contains("internal_port = 8080"), "must match the server's default PORT");
    let env = env_table(&manifest);
    assert!(env.contains(&("TRUSTED_PROXY_HOPS".to_string(), "1".to_string())));
}
