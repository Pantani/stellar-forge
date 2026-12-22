mod support;

use serde_json::Value;
use support::{append_manifest, init_rewards_project};

const PUBNET: &str = r#"
[networks.pubnet]
kind = "pubnet"
rpc_url = "https://rpc.mainnet.example"
horizon_url = "https://horizon.mainnet.example"
network_passphrase = "Public Global Stellar Network ; September 2015"
"#;

fn run(cwd: &std::path::Path, args: &[&str]) -> (bool, Value) {
    let output = support::cargo_cli()
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("stellar-forge command should run");
    let json: Value = serde_json::from_slice(&output.stdout).expect("stdout should be valid json");
    (output.status.success(), json)
}

#[test]
fn value_moving_command_is_refused_on_pubnet_without_confirmation() {
    let root = init_rewards_project();
    append_manifest(&root, PUBNET);

    // The guard fires right after network resolution, before token lookup, so a
    // token name is irrelevant to the refusal.
    let (success, json) = run(
        &root,
        &[
            "--json",
            "--network",
            "pubnet",
            "token",
            "mint",
            "points",
            "--to",
            "GDUKMGUGDZQK6YHYA5Z6AY2G4XDSZPSZ3SW5UN3ARVMO6QSRDWP5YLEX",
            "--amount",
            "100",
        ],
    );

    assert!(!success, "mint on pubnet should fail without --yes");
    assert_eq!(json["status"], "error");
    assert_eq!(json["data"]["error_code"], "unsafe");
    assert!(
        json["message"]
            .as_str()
            .expect("message should be a string")
            .contains("refused on pubnet"),
        "unexpected message: {}",
        json["message"]
    );
}

#[test]
fn dry_run_preview_is_allowed_on_pubnet() {
    let root = init_rewards_project();
    append_manifest(&root, PUBNET);

    // --dry-run never submits a transaction, so the guard must not block a
    // mainnet preview.
    let (_success, json) = run(
        &root,
        &[
            "--json",
            "--dry-run",
            "--network",
            "pubnet",
            "wallet",
            "pay",
            "--from",
            "alice",
            "--to",
            "GDUKMGUGDZQK6YHYA5Z6AY2G4XDSZPSZ3SW5UN3ARVMO6QSRDWP5YLEX",
            "--asset",
            "XLM",
            "--amount",
            "1",
        ],
    );

    let rendered = json.to_string();
    assert!(
        !rendered.contains("refused on pubnet"),
        "dry-run preview must not be blocked by the mainnet guard: {rendered}"
    );
}
