use gh_workflow::*;

use super::{
    runners::Platform,
    steps::{self, CommonPermissionSets as _, NamedJob, named},
    vars,
};

/// The crates that sign a user in to bex. Zed's own workflows are skipped in
/// this repository, so the tests of a crate that is not listed here do not run.
const PACKAGES: &str = "-p bex_auth -p client";

pub(crate) fn bex_tests() -> Workflow {
    let check = check_and_test();

    named::workflow()
        .with_minimal_permissions()
        .on(Event::default()
            .push(Push::default().add_branch("main"))
            .pull_request(PullRequest::default()))
        .concurrency(vars::one_workflow_per_non_main_branch())
        .add_env(("CARGO_TERM_COLOR", "always"))
        .add_env(("RUST_BACKTRACE", 1))
        .add_env(("CARGO_INCREMENTAL", 0))
        .add_job(check.name, check.job)
}

fn check_and_test() -> NamedJob {
    fn cache_rust_dependencies() -> Step<Use> {
        named::uses(
            "Swatinem",
            "rust-cache",
            "d1527c8f67ef9af357290475d4af4b0fab8f12e0", // v2.9.3
        )
        // A pull request with a failing test should not build every dependency
        // again on its next push.
        .add_with(("cache-on-failure", true))
    }

    // `clippy` turns on `test-support`, which can hide code that does not
    // compile in the app.
    fn cargo_check() -> Step<Run> {
        named::bash(format!("cargo check --locked {PACKAGES}"))
    }

    fn clippy() -> Step<Run> {
        named::bash(format!("./script/clippy {PACKAGES}"))
    }

    fn cargo_nextest() -> Step<Run> {
        named::bash(format!(
            "cargo nextest run --locked --no-fail-fast {PACKAGES}"
        ))
    }

    named::job(
        steps::use_clang(Job::default())
            .runs_on("ubuntu-24.04")
            .timeout_minutes(60u32)
            .add_step(
                Step::<Use>::from(steps::checkout_repo()).add_with(("persist-credentials", false)),
            )
            .add_step(steps::setup_cargo_config(Platform::Linux))
            .add_step(cache_rust_dependencies())
            .add_step(steps::setup_linux())
            .add_step(steps::cargo_install_nextest())
            .add_step(cargo_check())
            .add_step(clippy())
            .add_step(cargo_nextest()),
    )
}
