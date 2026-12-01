use std::process::ExitCode;

const PASSWORD_LENGTH: usize = 24;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn main() -> ExitCode {
    let password = match generate_password() {
        Ok(password) => password,
        Err(error) => {
            eprintln!("ipw: could not get random bytes: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!("{password}");
    ExitCode::SUCCESS
}

fn generate_password() -> Result<String, getrandom::Error> {
    let mut random_bytes = [0; PASSWORD_LENGTH];
    getrandom::fill(&mut random_bytes)?;

    // Each six-bit index has exactly four possible input bytes.
    let password = random_bytes
        .into_iter()
        .map(|byte| char::from(ALPHABET[usize::from(byte & 0b0011_1111)]))
        .collect();
    Ok(password)
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "CLI integration awaits word selection")
)]
fn render_password(components: &[&str]) -> String {
    components.concat()
}

#[cfg(test)]
mod tests {
    use super::render_password;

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
