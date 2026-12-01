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

The current Rust prototype picks three words independently from the filtered EFF Long Wordlist and adds three random digits in the four gaps around the words. It chooses uniformly among 16 layouts that allow at most two consecutive digits. Each interior gap without digits independently gets a hyphen or underscore with equal probability. It capitalizes the first letter of each word in a uniformly chosen nonempty subset of the three word positions. The 7,772 words, 16 digit layouts, three digits, and seven casing patterns give about 55.55 bits of min-entropy. The initial milestone is a reusable library and native CLI implementing the evaluated hybrid policy. Keep the policy description, dictionary, entropy model, and behavioral test cases portable across implementations.

## Verification

- Verify the chosen length rules, including variable lengths, allowed ASCII characters, mixed case, digits, punctuation, and absence of whitespace.
- Verify dictionary integrity, including uniqueness, word lengths, and permitted characters.
- Use deterministic randomness in tests to cover sampling boundaries, rejection paths, and random-source failures. Production uses the OS source.
- Check entropy assumptions against the actual policy and dictionary. Statistical checks can catch defects, while the entropy analysis establishes the security properties of the distribution.
- Verify CLI stdout, stderr, and exit status, and measure startup and generation performance. Check policy semantics consistently across supported targets.
- Require the release password policy to pass `pwqcheck -1`. When release automation is added, make this a blocking check against a deterministic set of passwords that exercises the supported layouts and short-word cases. Keep randomly sampled push checks advisory.

## Platforms and distribution

Start with an Apple-first native CLI. The project code is licensed under [Apache 2.0](LICENSE). The embedded wordlist is licensed under CC BY 4.0 as documented in [Third-party notices](THIRD_PARTY_NOTICES.md). The intended distribution is a public GitHub repository and Homebrew. Favor reproducible builds where practical. Verify project name availability before distribution.

Longer-term targets include Linux, Windows, iOS, and Android. WebAssembly and native bindings are possible future work. Evaluate Apple’s declarative password rules for compatibility. Direct integration with Apple’s built-in generator depends on an appropriate public API or Apple’s adoption of the library.

The initial release excludes password manager features, cloud synchronization, storage, accounts, subscriptions, browser extensions, server-side generation, and configurable password policies.
