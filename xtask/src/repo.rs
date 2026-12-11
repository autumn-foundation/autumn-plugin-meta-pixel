//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

use std::path::{Path, PathBuf};

use smop::prelude::*;

/// The specs of the `verus` task: files, or directories of `.rs` specs.
pub const VERUS_SPECS: &[&str] = &["verus/policy.rs"];

/// The Playwright version of the browser test.
const PLAYWRIGHT: &str = "playwright@1.56.1";

/// Where `e2e-setup` installs Playwright: `target/playwright`.
fn playwright_dir(root: &Path) -> PathBuf {
    root.join("target/playwright")
}

/// Installs Playwright and Chromium with its system packages.
fn e2e_setup(root: &Path) -> Result<()> {
    let dir = playwright_dir(root);
    fs::create_dir_all(&dir)?;
    sh::cmd("npm")
        .args(["install", "--no-audit", "--no-fund", "--prefix"])
        .arg(&dir)
        .arg(PLAYWRIGHT)
        .echo()
        .run()?;
    sh::cmd(dir.join("node_modules/.bin/playwright"))
        .args(["install", "--with-deps", "chromium"])
        .echo()
        .run()
}

/// Builds the example app and runs the browser test against it.
fn e2e(root: &Path) -> Result<()> {
    sh::cargo()
        .args(["build", "--locked", "--example", "app"])
        .dir(root)
        .echo()
        .run()?;
    sh::cmd("node")
        .arg("tests/e2e/browser.mjs")
        .env("NODE_PATH", playwright_dir(root).join("node_modules"))
        .dir(root)
        .echo()
        .run()
}

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CmdEnv(
            "warnings",
            &[("RUSTDOCFLAGS", "-D")],
            &["cargo", "doc", "--locked", "--no-deps"],
        )],
    },
    Task {
        name: "msrv",
        about: "Check each target on the MSRV toolchain (1.97.0). It wins over rust-toolchain.toml.",
        steps: &[Step::Toolchain(
            "1.97.0",
            &["check", "--locked", "--all-targets"],
        )],
    },
    Task {
        name: "test",
        about: "Run each test: unit, integration and doc tests.",
        steps: &[Step::Cargo(&["test", "--locked"])],
    },
    Task {
        name: "coverage",
        about: "Run the tests with coverage. Fail under 85% of the lines. Writes lcov.info.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--all-targets",
            "--fail-under-lines",
            "85",
            "--lcov",
            "--output-path",
            "lcov.info",
        ])],
    },
    Task {
        name: "doctest",
        about: "Run the README and API doc examples. Coverage does not run them.",
        steps: &[Step::Cargo(&["test", "--locked", "--doc"])],
    },
    Task {
        name: "js",
        about: "Run the loader tests (node --test, fake DOM).",
        steps: &[Step::Cmd("node", &["--test", "tests/js/*.test.mjs"])],
    },
    Task {
        name: "e2e-setup",
        about: "Install Playwright and Chromium (with system packages) into target/playwright.",
        steps: &[Step::Run("e2e-setup", e2e_setup)],
    },
    Task {
        name: "e2e",
        about: "Build the example app and run the Chromium test against it. Run e2e-setup first.",
        steps: &[Step::Run("e2e", e2e)],
    },
    Task {
        name: "verus",
        about: "Build Verus at the pinned commit and verify the policy spec.",
        steps: &[Step::Run("verus", crate::verus::run)],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy, test and js. The git hook runs this task.",
        steps: &[
            Step::Task("fmt"),
            Step::Task("clippy"),
            Step::Task("test"),
            Step::Task("js"),
        ],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "doc",
    "msrv",
    "coverage",
    "doctest",
    "js",
    "e2e-setup",
    "e2e",
    "verus",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["test", "pre-commit"];
