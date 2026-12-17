use std::{env, fs, io};

fn lex(mut input: &str) -> Result<Vec<&str>, String> {
    let mut tokens = Vec::new();
    while let Some(c) = input.chars().next() {
        if c.is_whitespace() {
            input = &input[c.len_utf8()..];
            continue;
        }
        if input.starts_with("//") {
            input = input.split_once('\n').map_or("", |(_, rest)| rest);
            continue;
        }
        let n = if c.is_alphabetic() || c == '_' {
            input.find(|x: char| !x.is_alphanumeric() && x != '_')
        } else if c.is_ascii_digit() {
            input.find(|x: char| !x.is_ascii_digit())
        } else if input.starts_with(":=") {
            Some(2)
        } else if "{}(),.=!".contains(c) {
            Some(1)
        } else {
            return Err(format!("unexpected character {c:?}"));
        }.unwrap_or(input.len());
        tokens.push(&input[..n]);
        input = &input[n..];
    }
    Ok(tokens)
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1)
        .ok_or_else(|| io::Error::other("usage: gws-compiler FILE"))?;
    let input = fs::read_to_string(path)?;
    let tokens = lex(&input).map_err(io::Error::other)?;
    println!("{tokens:?}");
    Ok(())
}

#[test]
fn scans_names_and_comments() {
    assert_eq!(lex("力 := 10 // comment").unwrap(), ["力", ":=", "10"]);
    assert!(lex("@").is_err());
}
