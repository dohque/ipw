// Copyright 2026 Ruslan Pilin
// SPDX-License-Identifier: Apache-2.0

use std::process::ExitCode;

const WORDS: &str = include_str!("../eff-long-wordlist.txt");
const WORD_COUNT: u64 = 7_772;

fn main() -> ExitCode {
    let password = match generate_password(pick_word) {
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
) -> Result<String, getrandom::Error> {
    let words = [pick()?, pick()?, pick()?];
    Ok(render_password(&words))
}

fn pick_word() -> Result<&'static str, getrandom::Error> {
    pick_word_with(getrandom::u32)
}

fn pick_word_with(
    mut draw: impl FnMut() -> Result<u32, getrandom::Error>,
) -> Result<&'static str, getrandom::Error> {
    // Accept only a range that contains the same number of draws for each index.
    let draw_range = u64::from(u32::MAX) + 1;
    let limit = draw_range - draw_range % WORD_COUNT;
    loop {
        let value = u64::from(draw()?);
        if value < limit {
            let index = (value % WORD_COUNT) as usize;
            return Ok(WORDS
                .lines()
                .nth(index)
                .expect("embedded dictionary length"));
        }
    }
}

fn render_password(components: &[&str]) -> String {
    components.concat()
}

#[cfg(test)]
mod tests {
    use super::{WORD_COUNT, WORDS, generate_password, pick_word, pick_word_with, render_password};
    use std::collections::HashSet;

    #[test]
    fn generated_password_renders_three_picked_words_in_order() {
        let mut words = ["really", "strong", "password"].into_iter();
        assert_eq!(
            generate_password(|| Ok(words.next().unwrap())).unwrap(),
            "reallystrongpassword"
        );
    }

    #[test]
    fn generation_propagates_word_selection_error() {
        let error = getrandom::Error::UNSUPPORTED;
        assert_eq!(generate_password(|| Err(error)), Err(error));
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
