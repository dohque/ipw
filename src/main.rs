// Copyright 2026 Ruslan Pilin
// SPDX-License-Identifier: Apache-2.0

use std::process::ExitCode;

const WORDS: &str = include_str!("../eff-long-wordlist.txt");
const WORD_COUNT: u64 = 7_772;
const PUNCTUATION: [&str; 5] = ["-", "_", "!", "@", "#"];
const DIGIT_LAYOUTS: [[usize; 5]; 12] = [
    [0, 0, 1, 1, 1],
    [0, 0, 1, 2, 0],
    [0, 0, 2, 1, 0],
    [0, 1, 0, 1, 1],
    [0, 1, 0, 2, 0],
    [0, 1, 1, 0, 1],
    [0, 1, 2, 0, 0],
    [0, 2, 0, 1, 0],
    [0, 2, 1, 0, 0],
    [1, 0, 1, 1, 0],
    [1, 1, 0, 1, 0],
    [1, 1, 1, 0, 0],
];

fn main() -> ExitCode {
    let password = match generate_password(pick_word, getrandom::u32) {
        Ok(password) => password,
        Err(error) => {
            eprintln!("ipw: could not get random bytes: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!("{password}");
    ExitCode::SUCCESS
}

fn generate_password(
    mut pick: impl FnMut() -> Result<&'static str, getrandom::Error>,
    mut draw: impl FnMut() -> Result<u32, getrandom::Error>,
) -> Result<String, getrandom::Error> {
    let words = [pick()?, pick()?, pick()?, pick()?];
    let layout = DIGIT_LAYOUTS[sample_index(DIGIT_LAYOUTS.len() as u64, &mut draw)?];
    let mut digits = String::with_capacity(3);
    for _ in 0..3 {
        digits.push(char::from(b'0' + sample_index(10, &mut draw)? as u8));
    }

    let mut remaining = digits.as_str();
    let mut groups = layout.map(|count| {
        let (group, rest) = remaining.split_at(count);
        remaining = rest;
        group
    });
    let punctuation_gap = groups[1..4]
        .iter()
        .position(|group| group.is_empty())
        .expect("one empty interior gap")
        + 1;
    groups[punctuation_gap] = PUNCTUATION[sample_index(PUNCTUATION.len() as u64, &mut draw)?];

    let case_mask = sample_index(15, &mut draw)? + 1;
    let mut words = words.map(str::to_owned);
    for (index, word) in words.iter_mut().enumerate() {
        if case_mask & (1 << index) != 0 {
            word[..1].make_ascii_uppercase();
        }
    }
    Ok(render_password(&[
        groups[0], &words[0], groups[1], &words[1], groups[2], &words[2], groups[3], &words[3],
        groups[4],
    ]))
}

fn pick_word() -> Result<&'static str, getrandom::Error> {
    pick_word_with(getrandom::u32)
}

fn pick_word_with(
    draw: impl FnMut() -> Result<u32, getrandom::Error>,
) -> Result<&'static str, getrandom::Error> {
    let index = sample_index(WORD_COUNT, draw)?;
    Ok(WORDS
        .lines()
        .nth(index)
        .expect("embedded dictionary length"))
}

fn sample_index(
    count: u64,
    mut draw: impl FnMut() -> Result<u32, getrandom::Error>,
) -> Result<usize, getrandom::Error> {
    // Accept only a range that contains the same number of draws for each index.
    let draw_range = u64::from(u32::MAX) + 1;
    let limit = draw_range - draw_range % count;
    loop {
        let value = u64::from(draw()?);
        if value < limit {
            return Ok((value % count) as usize);
        }
    }
}

fn render_password(components: &[&str]) -> String {
    components.concat()
}

#[cfg(test)]
mod tests {
    use super::{
        DIGIT_LAYOUTS, WORD_COUNT, WORDS, generate_password, pick_word, pick_word_with,
        render_password,
    };
    use std::collections::HashSet;

    #[test]
    fn digit_layouts_cover_all_valid_arrangements() {
        assert_eq!(DIGIT_LAYOUTS.iter().collect::<HashSet<_>>().len(), 12);
        for layout in DIGIT_LAYOUTS {
            assert_eq!(layout.len(), 5);
            assert_eq!(layout[1..4].iter().filter(|&&count| count == 0).count(), 1);
            assert_eq!(layout.iter().sum::<usize>(), 3);
            assert!(layout.iter().all(|&count| count <= 2));
        }
    }

    #[test]
    fn generation_renders_each_layout_and_punctuation_choice() {
        for (layout, counts) in DIGIT_LAYOUTS.iter().enumerate() {
            for (draw, punctuation) in [(0, "-"), (1, "_"), (2, "!"), (3, "@"), (4, "#")] {
                let mut words = ["really", "strong", "random", "password"].into_iter();
                let mut draws = [layout as u32, 7, 0, 4, draw, 0].into_iter();
                let password =
                    generate_password(|| Ok(words.next().unwrap()), || Ok(draws.next().unwrap()))
                        .unwrap();
                let mut parts = password.split(|c: char| c.is_ascii_alphabetic());
                let mut digits = "704";
                for (index, &count) in counts.iter().enumerate() {
                    let (group, rest) = digits.split_at(count);
                    digits = rest;
                    let expected = if (1..4).contains(&index) && group.is_empty() {
                        punctuation
                    } else {
                        group
                    };
                    let actual = if index == 0 {
                        parts.next().unwrap()
                    } else {
                        parts.find(|part| !part.is_empty()).unwrap_or_default()
                    };
                    assert_eq!(actual, expected);
                }
                assert_eq!(
                    password
                        .split(|c: char| !c.is_ascii_alphabetic())
                        .filter(|part| !part.is_empty())
                        .collect::<Vec<_>>(),
                    ["Really", "strong", "random", "password"]
                );
                assert_eq!(password.bytes().filter(u8::is_ascii_digit).count(), 3);
                assert_eq!(password.matches(['-', '_', '!', '@', '#']).count(), 1);
                assert_eq!(words.next(), None);
                assert_eq!(draws.next(), None);
            }
        }
    }

    #[test]
    fn generation_can_capitalize_every_nonempty_subset() {
        for mask in 1..=15 {
            let fixture = ["really", "strong", "random", "password"];
            let mut words = fixture.into_iter();
            let mut draws = [0, 7, 0, 4, 0, mask - 1].into_iter();
            let password =
                generate_password(|| Ok(words.next().unwrap()), || Ok(draws.next().unwrap()))
                    .unwrap();
            let actual = password
                .split(|c: char| !c.is_ascii_alphabetic())
                .filter(|part| !part.is_empty());
            let expected = fixture.iter().enumerate().map(|(index, word)| {
                let mut word = word.to_string();
                if mask & (1 << index) != 0 {
                    word[..1].make_ascii_uppercase();
                }
                word
            });
            assert!(actual.eq(expected), "casing mask {mask}");
            assert_eq!(draws.next(), None);
        }
    }

    #[test]
    fn capitalization_sampling_propagates_errors() {
        let error = getrandom::Error::UNSUPPORTED;
        let mut draws = [Ok(0), Ok(7), Ok(0), Ok(4), Ok(0), Err(error)].into_iter();
        assert_eq!(
            generate_password(|| Ok("really"), || draws.next().unwrap()),
            Err(error)
        );
        assert_eq!(draws.next(), None);
    }

    #[test]
    fn separator_sampling_propagates_errors() {
        let error = getrandom::Error::UNSUPPORTED;
        let mut draws = [Ok(0), Ok(7), Ok(0), Ok(4), Err(error)].into_iter();
        assert_eq!(
            generate_password(|| Ok("really"), || draws.next().unwrap()),
            Err(error)
        );
        assert_eq!(draws.next(), None);
    }

    #[test]
    fn generation_propagates_word_selection_error() {
        let error = getrandom::Error::UNSUPPORTED;
        assert_eq!(
            generate_password(|| Err(error), || unreachable!()),
            Err(error)
        );
    }

    #[test]
    fn digit_sampling_retries_and_propagates_errors() {
        let error = getrandom::Error::UNSUPPORTED;
        let mut draws = [Ok(0), Ok(u32::MAX), Ok(7), Err(error)].into_iter();
        assert_eq!(
            generate_password(|| Ok("really"), || draws.next().unwrap()),
            Err(error)
        );
        assert_eq!(draws.next(), None);
    }

    #[test]
    fn dictionary_contains_unique_lowercase_words() {
        let words: Vec<_> = WORDS.lines().collect();
        assert_eq!(words.len(), 7_772);
        assert_eq!(words.len() as u64, WORD_COUNT);
        assert_eq!(
            words.iter().copied().collect::<HashSet<_>>().len(),
            words.len()
        );
        assert!(words.iter().all(|word| is_lowercase_word(word)));
    }

    #[test]
    fn dictionary_is_prefix_free() {
        let mut words: Vec<_> = WORDS.lines().collect();
        words.sort_unstable();
        for pair in words.windows(2) {
            assert!(!pair[1].starts_with(pair[0]), "{:?}", pair);
        }
    }

    #[test]
    fn picked_word_contains_only_lowercase_ascii_letters() {
        assert!(is_lowercase_word(pick_word().unwrap()));
    }

    #[test]
    fn zero_picks_the_first_word() {
        assert_eq!(pick_word_with(|| Ok(0)), Ok("abacus"));
    }

    #[test]
    fn rejected_draw_is_retried() {
        let mut draws = [u32::MAX, 0].into_iter();
        assert_eq!(pick_word_with(|| Ok(draws.next().unwrap())), Ok("abacus"));
        assert_eq!(draws.next(), None);
    }

    #[test]
    fn random_source_error_is_propagated() {
        let error = getrandom::Error::UNSUPPORTED;
        assert_eq!(pick_word_with(|| Err(error)), Err(error));
    }

    fn is_lowercase_word(word: &str) -> bool {
        !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase())
    }

    #[test]
    fn rendered_password_contains_each_word() {
        let words = ["really", "strong", "password"];
        let password = render_password(&words);

        for word in words {
            assert!(
                password.contains(word),
                "rendered password is missing {word}"
            );
        }
    }
}
