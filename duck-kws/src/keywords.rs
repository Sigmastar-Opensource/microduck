use anyhow::{Context, Result, bail, ensure};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone)]
pub(crate) struct Keyword {
    pub tokens: Vec<i16>,
    pub text: String,
}
#[derive(Debug)]
pub(crate) struct Keywords {
    pub entries: Vec<Keyword>,
    pub max_len: usize,
}
impl Keywords {
    pub fn load(tokens: &Path, keywords: &Path) -> Result<Self> {
        let tokens_text = std::fs::read_to_string(tokens)
            .with_context(|| format!("read {}", tokens.display()))?;
        let keywords_text = std::fs::read_to_string(keywords)
            .with_context(|| format!("read {}", keywords.display()))?;
        Self::parse(&tokens_text, &keywords_text)
    }
    fn parse(token_text: &str, keyword_text: &str) -> Result<Self> {
        let mut tokens = HashMap::new();
        let mut ids = HashSet::new();
        for (line_no, line) in token_text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            ensure!(
                line.len() <= 4096 && tokens.len() < 4096,
                "token table too large"
            );
            let fields: Vec<_> = line.split_whitespace().collect();
            let disambiguation = fields[0]
                .strip_prefix('#')
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()));
            if line.starts_with('#') && !disambiguation {
                continue;
            }
            ensure!(
                fields.len() >= 2 && (fields.len() == 2 || fields[2].starts_with('#')),
                "invalid token line {}",
                line_no + 1
            );
            let id: i16 = fields[1].parse().context("invalid token id")?;
            ensure!(
                (0..4096).contains(&id) && (id < 197 || disambiguation),
                "out-of-range token ID {id}"
            );
            ensure!(
                tokens.insert(fields[0].to_owned(), id).is_none() && ids.insert(id),
                "duplicate token or ID at line {}",
                line_no + 1
            );
        }
        ensure!(
            (0..197).all(|id| ids.contains(&id)),
            "tokens must contain model IDs 0..196"
        );
        ensure!(
            tokens.get("<blk>") == Some(&0) && tokens.get("<unk>") == Some(&2),
            "expected <blk>=0 and <unk>=2"
        );
        let mut entries = Vec::new();
        let mut max_len = 0;
        for (line_no, line) in keyword_text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            ensure!(
                line.len() <= 4096 && entries.len() < 10000,
                "keyword table too large"
            );
            let Some((sequence, text)) = line.split_once('@') else {
                bail!(
                    "keyword line {} requires pinyin tokens @display text",
                    line_no + 1
                );
            };
            ensure!(
                !text.contains('@') && !text.trim().is_empty(),
                "invalid keyword display text"
            );
            let sequence: Vec<i16> = sequence
                .split_whitespace()
                .map(|token| {
                    let id = *tokens
                        .get(token)
                        .with_context(|| format!("unknown keyword token {token}"))?;
                    ensure!(
                        (1..197).contains(&id) && id != 2,
                        "reserved keyword token {token}"
                    );
                    Ok(id)
                })
                .collect::<Result<_>>()?;
            ensure!(
                !sequence.is_empty() && sequence.len() <= 128,
                "keyword needs 1..128 tokens"
            );
            max_len = max_len.max(sequence.len());
            entries.push(Keyword {
                tokens: sequence,
                text: text.trim().into(),
            });
        }
        ensure!(!entries.is_empty(), "empty keyword table");
        entries.sort_by_key(|keyword| std::cmp::Reverse(keyword.tokens.len()));
        Ok(Self { entries, max_len })
    }
    pub(crate) fn validate_voice(&self, config: &crate::VoiceConfig) -> Result<()> {
        for word in std::iter::once(&config.wake_word)
            .chain(config.bindings.iter().map(|binding| &binding.keyword))
        {
            ensure!(
                self.entries.iter().any(|entry| &entry.text == word),
                "voice keyword {word:?} missing from keywords.txt"
            );
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_table_and_keyword_validation() {
        let text = include_str!("../models/tokens.txt");
        let k = Keywords::parse(text, "n ǐ h ǎo @你好").unwrap();
        assert_eq!(k.max_len, 4);
        assert!(Keywords::parse(text, "你好").is_err());
        assert!(Keywords::parse(text, "<blk> @bad").is_err());
        assert!(Keywords::parse(text, "not-a-token @bad").is_err());
        assert!(Keywords::parse(&format!("{text}\n<blk> 0"), "n @test").is_err());
    }
}
