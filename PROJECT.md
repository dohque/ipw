# ipw — Instant Password

## Vision

`ipw` is a minimal, free, open-source, offline password generator. Its single default should produce secure, memorable passwords that work across a broad range of services without asking users to choose an algorithm, dictionary, or character set.

Random strings are hard to memorize, traditional Diceware passphrases can be long or conflict with site policies, and password managers serve a broader purpose. The original use case is a small number of root-of-trust credentials, such as password manager master passwords and Apple Account passwords.

Keep the implementation small, auditable, and dependency-light. Generation requires no account, network access, telemetry, or password persistence.

## CLI

The intended installation is `brew install ipw`. Running `ipw` with no arguments immediately writes one password followed by a newline to stdout. Write errors to stderr and return a nonzero exit status. Generation should be near-instant and work in pipelines such as `ipw | pbcopy`.

The initial release has one generation policy, no mandatory arguments, no prompts, no configuration files, and no startup output. Conventional `--help` and `--version` are acceptable.

## Password generation

Combine randomly selected recognizable words with random digits and punctuation. Illustrative shapes include:

```text
Mint7-Frog!Silk4-Drum
9Wolf!Pear-Rock3-Sand
Plum4!Desk7-Moon!Leaf
Lake8-Bear!Gold2-Wind
```

Optimize memorability, manual entry on desktop and mobile, length, security, and practical site compatibility together. Use ASCII, mixed case, digits, and commonly accepted punctuation. Exclude whitespace and avoid unnecessarily ambiguous or difficult-to-type characters.

Evaluate the following candidates before selecting the default.

| Property | Starting hypothesis |
|---|---|
| Total length | 18–24 characters, with variable output length |
| Word count | 4–5 |
| Individual word length | 3–5 characters |
| Digits | 2–4 |
| Punctuation | 1–3 characters from `!@#_-` |
| Case | Mixed |
| Entropy | At least 64 bits, preferably higher |

Analyze candidate structures mathematically and check them empirically against practical password rules. Services impose conflicting composition rules and length limits, so compatibility is an optimization target.

## Dictionary

Evaluate trustworthy, appropriately licensed wordlists, including EFF Diceware lists. Favor short, common words that international English speakers can recognize, pronounce, spell, and remember. Filter offensive or embarrassing terms and words with avoidable visual or phonetic ambiguity. Require unique ASCII words without spaces or punctuation.

Embed the chosen list at build time. Include its provenance and license, and use the final filtered list in the entropy analysis.

## Security model

- Use the operating system’s cryptographically secure random source through `getrandom`. Propagate failures explicitly.
- Sample words, digits, symbols, and any randomized placements without modulo bias. Use rejection sampling where needed.
- Evaluate the probability distribution of complete passwords with the algorithm and dictionary known to the attacker. Account for the filtered dictionary size, word selection, length constraints, capitalization, digit and symbol choices and placements, rejections, and collisions between generation paths. Evaluate the most probable output when stating an entropy floor.
- Keep generation offline and in memory. Passwords are never logged or persisted, and dictionaries are never downloaded at runtime.

## Rust architecture

Use Rust and Cargo. One package should expose a reusable library and a native CLI binary. Start with `src/lib.rs` for the library and `src/main.rs` for the executable. Add modules only when they make the implementation easier to understand or audit.

The initial library interface is conceptually `ipw::generate() -> Result<String, GenerateError>`. The library owns the policy, embedded dictionary, and secure randomness. The CLI owns argument handling, stdout, stderr, and exit status. Clipboard handling, storage, accounts, networking, and application lifecycle stay outside the core. Keep policy configuration internal.

The Rust CLI generates four independent words from the filtered EFF Long Wordlist, three independent digits, and one uniformly chosen punctuation mark from `!@#_-`. It chooses uniformly among 12 layouts where two word boundaries contain digits and the remaining boundary contains punctuation. The third digit can extend either digit boundary or appear at either end. It capitalizes the first letter of each word in a uniformly chosen nonempty subset of the four word positions. Output spans 16–40 characters and has about 71.47 bits of min-entropy across 7,772 words, 12 layouts, 1,000 digit sequences, five punctuation choices, and 15 casing patterns. The initial milestone also calls for a reusable library. Keep the policy description, dictionary, entropy model, and behavioral test cases portable across implementations.

### Generator cleanup

- Refactor the generator so layout selection and password rendering are easier to follow.
- Evaluate generating the 12 valid digit layouts from the policy rules in place of the handwritten table. Preserve uniform selection across the layouts.
- Derive the word count from the embedded dictionary so the sampling range stays in sync with the data.
- Use the existing deterministic tests to preserve the output format and sampling distribution during the refactor.

## Verification

- Verify the chosen length rules, including variable lengths, allowed ASCII characters, mixed case, digits, punctuation, and absence of whitespace.
- Build a compatibility matrix for testing candidate password presets against service policies. Cover accepted punctuation, which symbols satisfy special-character requirements, and length limits.
- Verify dictionary integrity, including uniqueness, word lengths, and permitted characters.
- Use deterministic randomness in tests to cover sampling boundaries, rejection paths, and random-source failures. Production uses the OS source.
- Check entropy assumptions against the actual policy and dictionary. Statistical checks can catch defects, while the entropy analysis establishes the security properties of the distribution.
- Verify CLI stdout, stderr, and exit status, and measure startup and generation performance. Check policy semantics consistently across supported targets.
- Require the release password policy to pass `pwqcheck -1`. When release automation is added, make this a blocking check against a deterministic set of passwords that exercises the supported layouts and short-word cases. Keep randomly sampled push checks advisory.

## Platforms and distribution

Start with an Apple-first native CLI. The project code is licensed under [Apache 2.0](LICENSE). The embedded wordlist is licensed under CC BY 4.0 as documented in [Third-party notices](THIRD_PARTY_NOTICES.md). The intended distribution is a public GitHub repository and Homebrew. Favor reproducible builds where practical. Verify project name availability before distribution.

Longer-term targets include Linux, Windows, iOS, and Android. WebAssembly and native bindings are possible future work. Evaluate Apple’s declarative password rules for compatibility. Direct integration with Apple’s built-in generator depends on an appropriate public API or Apple’s adoption of the library.

The initial release excludes password manager features, cloud synchronization, storage, accounts, subscriptions, browser extensions, server-side generation, and configurable password policies.

### Release roadmap

- Write a repository README covering what `ipw` does, how to install and use it, and how to build and test it from source.
- Create a GitHub Pages site with installation instructions, usage examples, and links to source and releases.
- Build and test the CLI on Linux and Windows in CI alongside macOS coverage.
- Create versioned GitHub Releases with tested binaries and release notes. Apply the blocking release checks and include the license and third-party notices with distributed binaries.
- Publish through Homebrew, starting with a project-maintained tap.
- Add Ubuntu and Chocolatey packages, then evaluate other package managers.
