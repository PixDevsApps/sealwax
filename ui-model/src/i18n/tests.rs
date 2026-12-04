use super::*;
use fluent_syntax::ast::{self, Entry, Expression, InlineExpression, PatternElement};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Each message's variables, by id.
type Messages = BTreeMap<String, BTreeSet<String>>;

fn messages(language: Language) -> Messages {
    let source = source(language);
    let resource = match fluent_syntax::parser::parse(source) {
        Ok(resource) => resource,
        Err((_, errors)) => panic!("{} doesn't parse: {errors:?}", language.tag()),
    };
    let mut messages = Messages::new();
    for entry in resource.body {
        match entry {
            Entry::Message(message) => {
                let id = message.id.name.to_owned();
                assert!(
                    message.attributes.is_empty(),
                    "{}: {id} has attributes; give each text a message of its own",
                    language.tag()
                );
                let mut variables = BTreeSet::new();
                let pattern = message
                    .value
                    .unwrap_or_else(|| panic!("{}: {id} has no value", language.tag()));
                pattern_variables(&pattern, &mut variables);
                let duplicate = messages.insert(id.clone(), variables);
                assert!(duplicate.is_none(), "{}: {id} twice", language.tag());
            }
            Entry::Term(term) => {
                panic!("{}: term -{} (none are used)", language.tag(), term.id.name)
            }
            Entry::Junk { content } => panic!("{}: can't read {content:?}", language.tag()),
            Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => {}
        }
    }
    messages
}

fn pattern_variables(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            expression_variables(expression, out);
        }
    }
}

fn expression_variables(expression: &Expression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        Expression::Select { selector, variants } => {
            inline_variables(selector, out);
            for variant in variants {
                pattern_variables(&variant.value, out);
            }
        }
        Expression::Inline(inline) => inline_variables(inline, out),
    }
}

fn inline_variables(inline: &InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match inline {
        InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference { arguments, .. } => {
            for argument in &arguments.positional {
                inline_variables(argument, out);
            }
            for argument in &arguments.named {
                inline_variables(&argument.value, out);
            }
        }
        InlineExpression::Placeable { expression } => expression_variables(expression, out),
        InlineExpression::MessageReference { id, .. } => {
            panic!("a reference to {}: write the words out", id.name)
        }
        InlineExpression::TermReference { id, .. } => panic!("a reference to -{}", id.name),
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
    }
}

#[test]
fn every_catalog_reads_and_holds_only_englishs_messages_with_its_variables() {
    let english = messages(Language::English);
    assert!(english.len() > 100);
    for language in Language::ALL {
        for (id, variables) in messages(language) {
            let Some(source) = english.get(&id) else {
                panic!("{}: {id} isn't in the English catalog", language.tag());
            };
            assert!(
                variables.is_subset(source),
                "{}: {id} uses {variables:?}; English has {source:?}",
                language.tag()
            );
        }
        // Fluent reads the whole catalog too, with nothing defined twice.
        let resource = FluentResource::try_new(source(language).to_owned())
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", language.tag()));
        let mut bundle: FluentBundle<FluentResource> =
            FluentBundle::new_concurrent(vec![language.tag().parse().unwrap_or_default()]);
        if let Err(errors) = bundle.add_resource(resource) {
            panic!("{}: {errors:?}", language.tag());
        }
    }
}

#[test]
fn the_complete_catalogs_have_every_english_message() {
    let english = messages(Language::English);
    for language in COMPLETE {
        let translated = messages(language);
        let missing: Vec<&String> = english
            .keys()
            .filter(|id| !translated.contains_key(*id))
            .collect();
        assert!(
            missing.is_empty(),
            "{} is kept complete (i18n::COMPLETE); add these to ui-model/i18n/{}.ftl: {missing:?}",
            language.tag(),
            language.tag()
        );
    }
}

#[test]
fn every_language_tag_is_a_language_identifier() {
    for language in Language::ALL {
        if language != Language::Pseudo {
            let id: unic_langid::LanguageIdentifier = language.tag().parse().unwrap();
            assert_eq!(id.to_string(), language.tag());
        }
    }
}

#[test]
fn a_missing_message_falls_back_to_english_then_to_its_id() {
    assert_eq!(text_in(Language::English, "category-view", None), "View");
    assert_eq!(
        text_in(Language::English, "no-such-message", None),
        "no-such-message"
    );
    assert!(has("category-view"));
    assert!(!has("no-such-message"));
}

#[test]
fn variables_and_plurals_are_the_catalogs() {
    let mut args = Args::new();
    args.set("number", 3);
    assert_eq!(
        text_in(Language::English, "action-go-to-account", Some(&args)),
        "Go to Account 3"
    );
    // A variable left out is shown as its name, never as an empty string.
    assert_eq!(
        text_in(Language::English, "action-go-to-account", None),
        "Go to Account {$number}"
    );
}

#[test]
fn the_pseudo_locale_accents_lengthens_and_brackets_only_the_catalogs_words() {
    assert_eq!(text_in(Language::Pseudo, "category-view", None), "[Vïéŵ ~]");
    assert_eq!(text_in(Language::Pseudo, "action-quit", None), "[Qûït ~]");
    let mut args = Args::new();
    args.set("number", "sealwax");
    let text = text_in(Language::Pseudo, "action-go-to-account", Some(&args));
    assert!(
        text.starts_with("[Göt") || text.starts_with("[Gö"),
        "{text}"
    );
    assert!(
        text.contains(" sealwax ~"),
        "the value stays as it is: {text}"
    );
    assert_eq!(
        pseudo_text("<b>Sealwax</b> &amp; mail"),
        "<b>Ŝéàľŵàẋ</b> &amp; màïľ"
    );
    assert_eq!(pseudo_wrap("Sealwax"), "[Sealwax ~~]");
    // A message inside another isn't lengthened twice.
    assert_eq!(
        pseudo_wrap("[1 account ~~] · all synced"),
        "[[1 account ~~] · all synced ~~~]"
    );
}

#[test]
fn english_is_the_language_until_one_is_set() {
    // Tests never set it, so every test reads English.
    assert_eq!(language(), Language::English);
    assert_eq!(crate::tr!("category-rules"), "Rules");
    assert_eq!(
        crate::tr!("action-go-to-account", number = 9),
        "Go to Account 9"
    );
}

/// The workspace's Rust sources outside the vendored and archived crates.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if path.is_dir() {
                if !matches!(
                    name.as_ref(),
                    "target" | "vendor" | "archive" | "fuzz" | ".git"
                ) {
                    walk(&path, out);
                }
            } else if name.ends_with(".rs")
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                // Comments may show calls that aren't made.
                let code: String = text
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .map(|line| format!("{line}\n"))
                    .collect();
                out.push((path, code));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut out = Vec::new();
    for crate_dir in [
        "app",
        "domain",
        "ui-model",
        "infrastructure",
        "engine",
        "uitest",
    ] {
        walk(&root.join(crate_dir), &mut out);
    }
    // This file's own examples aren't the app's.
    out.retain(|(path, _)| !path.ends_with("i18n/tests.rs"));
    out
}

/// Each `tr!("id", name = value, ...)` in `text`: the id and the variables' names.
fn tr_calls(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut calls = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("tr!(") {
        // `include_str!(` and the like aren't calls of `tr!`.
        let word = rest[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        rest = &rest[start + 4..];
        if word {
            continue;
        }
        let trimmed = rest.trim_start();
        let Some(literal) = trimmed.strip_prefix('"') else {
            continue;
        };
        let Some(end) = literal.find('"') else {
            break;
        };
        let id = literal[..end].to_owned();
        // The call's arguments, up to its closing parenthesis.
        let mut depth = 1;
        let mut args_end = 0;
        for (index, c) in rest.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth == 0 {
                        args_end = index;
                        break;
                    }
                }
                _ => {}
            }
        }
        let args = &rest[..args_end];
        let mut names = BTreeSet::new();
        let mut depth = 0;
        for (index, c) in args.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => {
                    let after = args[index + 1..].trim_start();
                    let name: String = after
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    let tail = after[name.len()..].trim_start();
                    if !name.is_empty() && tail.starts_with('=') && !tail.starts_with("==") {
                        names.insert(name);
                    }
                }
                _ => {}
            }
        }
        calls.push((id, names));
    }
    calls
}

#[test]
fn every_tr_names_an_english_message_with_its_variables() {
    let english = messages(Language::English);
    let mut checked = 0;
    for (path, text) in sources() {
        for (id, names) in tr_calls(&text) {
            let Some(variables) = english.get(&id) else {
                panic!("{}: tr!(\"{id}\") isn't in en.ftl", path.display());
            };
            assert_eq!(
                &names,
                variables,
                "{}: tr!(\"{id}\") gives {names:?}; en.ftl uses {variables:?}",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 0);
}

#[test]
fn every_english_message_is_used() {
    let sources = sources();
    for id in messages(Language::English).keys() {
        // The registry's titles are `action-<name>`.
        if id.starts_with("action-") {
            continue;
        }
        let quoted = format!("\"{id}\"");
        assert!(
            sources.iter().any(|(_, text)| text.contains(&quoted)),
            "en.ftl's {id} is used nowhere"
        );
    }
}

#[test]
fn tr_calls_are_read_with_their_variables() {
    let calls = tr_calls(
        r#"let a = tr!("one"); let s = include_str!("x.js");
           let b = tr!("two", count = items.len(), name = f(x, y));
           let c = tr!(
               "three",
               flag = a == b,
           );"#,
    );
    let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        calls,
        [
            ("one".to_owned(), BTreeSet::new()),
            ("two".to_owned(), names(&["count", "name"])),
            ("three".to_owned(), names(&["flag"])),
        ]
    );
}
