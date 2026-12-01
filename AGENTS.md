# Repository instructions

## Test-driven development

- For new behavior or a bug fix, write a focused test first. Run it against the current code and confirm it fails for the expected reason.
- Make the smallest implementation change that passes the test. Refactor with the tests passing, then run `cargo test`, `cargo fmt --check`, and `cargo clippy -- -D warnings`.
- Test behavior and documented guarantees. For password generation, use deterministic test inputs to exercise sampling and failure paths. Check the policy's length constraints rather than assuming every password has the same length.
- For behavior-preserving refactors, run the relevant tests before and after. Add a characterization test first if existing coverage misses the behavior being refactored.
