use rustforge_core::{slug, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Branch {
    pub name: String,
    pub description: Option<String>,
    pub build_id: Option<String>,
    pub updated_at: Option<u64>,
    pub password_required: bool,
}

impl Branch {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            description: None,
            build_id: None,
            updated_at: None,
            password_required: false,
        }
    }
}

pub fn fallback() -> Vec<Branch> {
    ["public", "staging"].into_iter().map(Branch::new).collect()
}

#[derive(Debug, PartialEq)]
pub(crate) enum Token {
    Text(String),
    Open,
    Close,
}

pub(crate) fn tokens(input: &str) -> impl Iterator<Item = Token> + '_ {
    let mut chars = input.chars().peekable();
    std::iter::from_fn(move || {
        while let Some(ch) = chars.next() {
            match ch {
                '{' => return Some(Token::Open),
                '}' => return Some(Token::Close),
                '/' if chars.peek() == Some(&'/') => {
                    for ch in chars.by_ref() {
                        if ch == '\n' {
                            break;
                        }
                    }
                }
                '"' => {
                    let mut value = String::new();
                    while let Some(ch) = chars.next() {
                        match ch {
                            '"' => return Some(Token::Text(value)),
                            '\\' if matches!(chars.peek(), Some('"' | '\\')) => {
                                if let Some(escaped) = chars.next() {
                                    value.push(escaped);
                                }
                            }
                            _ => value.push(ch),
                        }
                    }
                    return None;
                }
                _ => {}
            }
        }
        None
    })
}

pub fn parse(output: &str) -> Result<Vec<Branch>> {
    let branch_block = output
        .split_inclusive('\n')
        .scan(0, |offset, line| {
            *offset += line.len();
            Some((*offset, line))
        })
        .find_map(|(offset, line)| (line.trim() == "\"branches\"").then_some(&output[offset..]))
        .ok_or("SteamCMD did not return the Rust Dedicated Server branch list.")?;
    let mut stream = tokens(branch_block);
    if stream.next() != Some(Token::Open) {
        return Err("Invalid Steam branch metadata.".into());
    }
    let mut branches = Vec::new();
    loop {
        let name = match stream.next() {
            Some(Token::Text(name)) => name,
            Some(Token::Close) => break,
            _ => return Err("Incomplete Steam branch metadata.".into()),
        };
        if stream.next() != Some(Token::Open) {
            return Err("Invalid Steam branch entry.".into());
        }
        let mut branch = Branch::new(&name);
        loop {
            let key = match stream.next() {
                Some(Token::Text(key)) => key,
                Some(Token::Close) => break,
                _ => return Err("Incomplete Steam branch entry.".into()),
            };
            let Some(Token::Text(value)) = stream.next() else {
                return Err("Invalid Steam branch field.".into());
            };
            match key.as_str() {
                "description" if !value.is_empty() => branch.description = Some(value),
                "buildid"
                    if value.bytes().all(|byte| byte.is_ascii_digit()) && !value.is_empty() =>
                {
                    branch.build_id = Some(value)
                }
                "timeupdated" => branch.updated_at = value.parse().ok(),
                "pwdrequired" => branch.password_required = matches!(value.as_str(), "1" | "true"),
                _ => {}
            }
        }
        if slug(&name).is_ok() && !branches.iter().any(|item: &Branch| item.name == name) {
            branches.push(branch);
        }
    }
    if !branches.iter().any(|item| item.name == "public") {
        return Err("Steam metadata did not include the public branch.".into());
    }
    branches.sort_by(|left, right| branch_rank(&left.name).cmp(&branch_rank(&right.name)));
    Ok(branches)
}

fn branch_rank(name: &str) -> (u8, &str) {
    (
        match name {
            "public" => 0,
            "staging" => 1,
            _ => 2,
        },
        name,
    )
}
