# ipw — Instant Password

`ipw` is a small, offline command-line tool for generating passwords built from recognizable words. Run it with no arguments to get one password on stdout.

## Install

With Rust and Cargo installed:

```sh
cargo install --locked --git https://github.com/dohque/ipw.git
ipw
```

A password might look like `7Mint0frog@Silk4drum`. Use it only as an illustration.

## How it works

Each password contains four randomly chosen words, three digits, and one punctuation mark from `!@#_-`. Word initials are randomly capitalized. The current policy produces 16–40 characters with about 71.47 bits of min-entropy.

The generator uses your operating system’s secure random source and an embedded EFF wordlist. It works offline, has no telemetry, and stores no passwords.

## Feedback

If a service rejects the format or part of the password is hard to type or remember, [open a GitHub issue](https://github.com/dohque/ipw/issues). Share the service’s error message or describe the character type that caused trouble. Omit the generated password.

## License

The code is licensed under [Apache 2.0](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for the wordlist license and attribution.
