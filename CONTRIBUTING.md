# Contributing to Flash Draft

Writers can help by testing a workflow, sharing an original example or pointing out where a command is hard to find. Developers can start with [open issues](https://github.com/ASRx13/Flash-Draft/issues) or the [roadmap](docs/ROADMAP.md).

Use [Discussions](https://github.com/ASRx13/Flash-Draft/discussions) for questions and design ideas. For a vulnerability, follow [SECURITY.md](SECURITY.md). Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Report a writing problem

Start with the smallest invented scene that demonstrates the issue. Include the version from Help → About, Windows version, steps, expected behavior and what happened. For a formatting issue, mention the element, paper settings and whether it appears in the editor, preview or exported copy. For language issues, include the keyboard layout or input method.

Keep unreleased scripts, shared review logs, customer files, proprietary templates, decompiled material and personal paths out of reports and commits.

## Build a change

Use Windows x64, a current stable Rust MSVC toolchain, Visual Studio C++ build tools and the Windows SDK. Fork the project, clone your fork and point `upstream` at the original repository. If that remote is already configured, skip the first command.

```powershell
git remote add upstream https://github.com/ASRx13/Flash-Draft.git
git fetch upstream
git switch -c fix/describe-the-change upstream/beta
cargo run --locked --target-dir Build/cargo
```

| Area | Start here |
| --- | --- |
| Editing and pagination | `src/editor.rs`, `src/model.rs`, `src/shaping.rs` |
| Window, ribbon and panels | `src/main.rs`, `src/ui.rs`, `src/panels.rs`, `src/views.rs` |
| Import, export and printing | `src/files.rs`, `src/export.rs`, `src/print.rs` |
| Settings, backups and shared review | `src/preferences.rs`, `src/storage.rs`, `src/review.rs` |
| Packaging | `build.ps1`, `installer/` |

## Verify and submit

```powershell
cargo fmt --all --check
.\build.ps1 -SelfTest
python scripts/notices.py --check
```

The self-test starts the native app with a temporary profile and writes captures to `Build/previews`. Run `.\build.ps1` without the switch for a headless test and portable build. Use the [release guide](docs/RELEASE.md) for setup changes.

- Include a regression test for bug fixes where practical. Use original synthetic data. The test suite needs no external screenplay collection.
- Commit Cargo.lock with dependency changes. After a locked Windows build, run `python scripts/notices.py` with Python 3.10 or later, inspect changed notices and include them in the PR.
- For visual changes, inspect the generated screenshots for private details before copying selected images into `docs/screenshots`.
- Open a focused pull request against **beta**. Describe the writer-facing result, verification and any gaps. Maintainers promote reviewed changes from **beta** into **main**.

Submit only material you are authorized to share under the [MIT license](LICENSE). Identify third-party material, its source and applicable license in your pull request.
