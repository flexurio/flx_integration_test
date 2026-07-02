use crate::runner::StepResult;
use colored::Colorize;

/// Prints a pass/fail line per step (with status/field mismatch detail) plus
/// a final summary, and returns whether every step passed.
pub fn print(results: &[StepResult]) -> bool {
    for result in results {
        let passed = result.passed();
        let status_label = if passed { "PASS".green().bold() } else { "FAIL".red().bold() };

        println!("[{status_label}] {} {} — {}", result.method, result.endpoint, result.name);

        if let Some(err) = &result.error {
            println!("    {} {}", "error:".red(), err);
            continue;
        }

        if result.actual_status != Some(result.expect_status) {
            println!(
                "    {} expected status {}, got {:?}",
                "status:".yellow(),
                result.expect_status,
                result.actual_status
            );
        }

        if let Some(compare) = &result.compare {
            for mismatch in &compare.mismatches {
                let actual = mismatch
                    .actual
                    .as_ref()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "<missing>".to_string());
                println!(
                    "    {} field `{}` expected {}, got {}",
                    "mismatch:".yellow(),
                    mismatch.field,
                    mismatch.expected,
                    actual
                );
            }
        }
    }

    let passed_count = results.iter().filter(|r| r.passed()).count();
    let failed_count = results.len() - passed_count;

    println!();
    println!(
        "{} passed, {} failed, {} total",
        passed_count.to_string().green(),
        failed_count.to_string().red(),
        results.len()
    );

    failed_count == 0
}
