## What changes

<!-- What an application or a server sees differently, and why. Link the issue if there is one. -->

## Requirements

<!-- The rows of docs/requirements.md that this adds or changes, such as REQ-A-035, or "none". -->

## Tests

- [ ] The new or changed test was seen failing before the change
- [ ] `cargo test --locked --workspace --all-features`
- [ ] `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- [ ] `bash tools/check-requirements.sh`
- [ ] Devices it ran on, if the change is about what a device shows:
