use anyhow::{Context as _, Result};
use clap::Parser;
use flexurio_integration_test::{report, runner, scenario::Scenario};
use std::fs;
use std::path::PathBuf;

/// Run a JSON-defined sequence of CRUD integration test steps against an HTTP API.
#[derive(Parser)]
struct Args {
    /// Path to the scenario JSON file.
    scenario_file: PathBuf,

    /// Override the `config.base_url` defined in the scenario file.
    #[arg(long)]
    base_url: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let raw = fs::read_to_string(&args.scenario_file)
        .with_context(|| format!("failed to read scenario file `{}`", args.scenario_file.display()))?;
    let mut scenario: Scenario = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse scenario file `{}`", args.scenario_file.display()))?;

    if let Some(base_url) = args.base_url {
        scenario.config.base_url = base_url;
    }

    let scenario_dir = args
        .scenario_file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let client = reqwest::Client::new();
    let results = runner::run(&client, &scenario, &scenario_dir).await;
    let all_passed = report::print(&results);

    if !all_passed {
        std::process::exit(1);
    }

    Ok(())
}
