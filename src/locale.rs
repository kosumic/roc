//! Native readers share printed names and sources with the two offline pages.
//! Keep this module in the CLI, outside the WebAssembly engine.
use crate::{deck, flavor};
use std::collections::HashMap;
use std::env;

pub const NAMES: &str = include_str!("../locales/names.tsv");
pub const UI: &str = include_str!("../locales/ui.tsv");
pub const HISTORY: &str = include_str!("../locales/history.tsv");

#[derive(Clone, Copy, PartialEq)]
pub enum Language {
    Chinese,
    English,
    Japanese,
}

impl Language {
    pub fn parse(code: &str) -> Option<Self> {
        match code
            .trim()
            .split(['-', '_', '.', '@'])
            .next()?
            .to_ascii_lowercase()
            .as_str()
        {
            "zh" => Some(Self::Chinese),
            "en" => Some(Self::English),
            "ja" => Some(Self::Japanese),
            _ => None,
        }
    }

    pub fn system() -> Self {
        // Use the message locale for terminal output. An explicit LC_ALL
        // overrides the category setting, even for an unsupported locale.
        for key in ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"] {
            if let Ok(value) = env::var(key)
                && !value.trim().is_empty()
            {
                return value
                    .split(':')
                    .find_map(Self::parse)
                    .unwrap_or(Self::Chinese);
            }
        }
        Self::Chinese
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Chinese => "zh-CN",
            Self::English => "en",
            Self::Japanese => "ja",
        }
    }
}

pub struct Reader {
    lang: Language,
    text: HashMap<&'static str, &'static str>,
    names: HashMap<String, &'static str>,
}

// Historical spellings often appear with a typewriter apostrophe or without
// hyphens. The same spellings are accepted by the browser's card search.
fn search_key(name: &str) -> String {
    name.chars()
        .filter(|c| {
            !c.is_whitespace() && !matches!(c, '.' | ',' | '\'' | '’' | '-' | '–' | '‘' | '‐' | '‑')
        })
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ü' { 'u' } else { c })
        .collect()
}

impl Reader {
    pub fn new(lang: Language) -> Self {
        let mut text = HashMap::new();
        let mut names = HashMap::new();
        for table in [NAMES, UI, HISTORY, include_str!("../locales/cli.tsv")] {
            for line in table
                .lines()
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
            {
                let mut fields = line.split('\t');
                let (Some(zh), Some(en), Some(ja)) = (fields.next(), fields.next(), fields.next())
                else {
                    continue;
                };
                if table == NAMES && flavor::fields_for(zh).is_some() {
                    for name in [zh, en, ja] {
                        names.insert(search_key(name), zh);
                    }
                }
                text.insert(
                    zh,
                    match lang {
                        Language::Chinese => zh,
                        Language::English => en,
                        Language::Japanese => ja,
                    },
                );
            }
        }
        Self { lang, text, names }
    }

    pub fn tr<'a>(&self, id: &'a str) -> &'a str {
        self.text.get(id).copied().unwrap_or(id)
    }

    fn resolve<'a>(&self, name: &'a str) -> &'a str {
        self.names.get(&search_key(name)).copied().unwrap_or(name)
    }

    pub fn story(&self, query: &str) -> Option<String> {
        let name = self.resolve(query);
        if self.lang == Language::Chinese {
            return flavor::read(name);
        }
        let [kind, _, _, url] = flavor::fields_for(name)?;
        let mut heading = vec![self.tr(name)];
        if deck::TOKENS.contains(&name) {
            heading.push(self.tr("衍生单位"));
        }
        if deck::FACTIONS.contains(&name) {
            heading.push(self.tr("派系"));
        }
        heading.push(self.tr(kind));
        let body = self.text.get(format!("note:{name}").as_str())?;
        let credit = self.text.get(format!("credit:{name}").as_str())?;
        let quoted = match (kind, self.lang) {
            ("史事", _) => body.to_string(),
            (_, Language::Japanese) => format!("「{body}」"),
            _ => format!("“{body}”"),
        };
        Some(format!(
            "{}\n{quoted}\n{credit}\n{url}",
            heading.join(" · ")
        ))
    }

    // The first line may contain two multiword faction names. Only split
    // at a boundary that identifies two real factions.
    fn header(&self, line: &str) -> String {
        let faction = self.resolve(line);
        if deck::FACTIONS.contains(&faction) {
            return faction.to_owned();
        }
        for (i, _) in line.match_indices(char::is_whitespace) {
            let left = self.resolve(line[..i].trim());
            let right = self.resolve(line[i..].trim());
            if deck::FACTIONS.contains(&left) && deck::FACTIONS.contains(&right) {
                return format!("{left} {right}");
            }
        }
        line.to_owned()
    }

    pub fn check(&self, list: &str) -> Result<String, String> {
        let mut lines = list.lines().map(str::trim).filter(|s| !s.is_empty());
        let mut canonical = self.header(lines.next().unwrap_or_default());
        for line in lines {
            canonical.push('\n');
            if let Some((count, name)) = line.split_once(char::is_whitespace) {
                canonical.push_str(count);
                canonical.push(' ');
                canonical.push_str(self.resolve(name.trim()));
            } else {
                canonical.push_str(line);
            }
        }
        if self.lang == Language::Chinese {
            deck::check(&canonical)
        } else {
            deck::check_in(&canonical, |key| self.tr(key), " / ")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck::{CARDS, FACTIONS, TOKENS};

    #[test]
    fn story_lookup_accepts_period_spellings_and_names_in_other_languages() {
        let english = Reader::new(Language::English);
        let japanese = Reader::new(Language::Japanese);
        for (zh, en, ja) in [
            ("孙文", "Sun Yat-sen", "孫文"),
            ("蒋介石", "Chiang Kai-shek", "蒋介石"),
            ("张作霖", "Chang Tso-lin", "張作霖"),
            ("宋子文", "T. V. Soong", "宋子文"),
            ("陈炯明", "Ch’en Chiung-ming", "陳炯明"),
            ("北京", "Peking", "北京"),
            ("广州", "Canton", "広州"),
            ("南京", "Nanking", "南京"),
            ("奉天", "Mukden", "奉天"),
        ] {
            assert!(english.story(ja).unwrap().starts_with(en));
            assert!(japanese.story(en).unwrap().starts_with(ja));
            assert_eq!(english.story(zh), english.story(en));
        }
        assert_eq!(english.story("ch'en chiung ming"), english.story("陈炯明"));
        assert_eq!(english.story("tvsoong"), english.story("宋子文"));
        assert!(japanese.story("Sun Yat-sen").unwrap().contains("天下は公"));
    }

    #[test]
    fn translated_stories_keep_the_same_source_for_the_entire_catalogue() {
        for reader in [
            Reader::new(Language::English),
            Reader::new(Language::Japanese),
        ] {
            for name in CARDS.iter().map(|c| c.0).chain(TOKENS).chain(FACTIONS) {
                let printed = reader
                    .story(name)
                    .unwrap_or_else(|| panic!("missing story for {name}"));
                let original = flavor::read(name).unwrap();
                let title = printed.split(" · ").next().unwrap();
                assert_eq!(reader.story(title).unwrap(), printed);
                assert_ne!(printed.lines().nth(1), original.lines().nth(1), "{name}");
                assert_eq!(printed.lines().last(), original.lines().last(), "{name}");
            }
        }
    }

    #[test]
    fn mixing_printed_names_does_not_change_legality_or_allow_extra_copies() {
        let english = Reader::new(Language::English);
        let chinese = include_str!("../decks/revolution.txt");
        let mixed = chinese
            .replace("革命派", "Revolutionaries")
            .replace("孙文", "Sun Yat-sen")
            .replace("广州", "広州");
        assert_eq!(
            english.check(chinese).unwrap(),
            english.check(&mixed).unwrap()
        );
        let duplicate = mixed.replace("北京", "Canton");
        assert!(english.check(&duplicate).unwrap_err().contains("Canton"));
        let alliance = "Chihli Clique Kwangtung Salvation Army\n1 陳炯明\n1 Ch'en Chiung-ming";
        assert!(
            english
                .check(alliance)
                .unwrap_err()
                .contains("Ch’en Chiung-ming")
        );
    }
}
